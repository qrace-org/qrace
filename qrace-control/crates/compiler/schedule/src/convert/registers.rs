// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The qubits and bits of a program: which device element and which label each stands for.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use rfqontrol_error::{Detail, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    self, Expression, ExpressionKind, Identifier, IndexElement, IndexItem, IndexedIdentifier,
    Operand, RangeDefinition, Span, Statement, StatementKind,
};

use super::values::Variables;
use super::work::Work;
use super::{get_error, rules};

/// The most qubits, or bits, one declaration makes.
pub(crate) const MAX_SIZE: u32 = 65_536;
const HARDWARE_PREFIX: char = '$';
/// The most qubits that a `delay` on all of them is given to one by one.
const MAX_NAMED: u32 = 10_000;

/// The declared qubits and bits, and the aliases of them.
///
/// Qubits are numbered in the order they are declared, and qubit `n` is the device element
/// `q<n>`, or the one the device's rules number so, as the hardware qubit `$n` is.
#[derive(Clone, Debug, Default)]
pub(crate) struct Registers {
    qubits: BTreeMap<String, Register>,
    bits: BTreeMap<String, Option<u32>>,
    /// The bits that a `cal` declared: calibrations see them, and the program does not.
    bits_of_calibration: BTreeSet<String>,
    /// Each with how many blocks deep it was declared; one that hides another is after it.
    aliases: Vec<(usize, String, Alias)>,
    /// Whether hardware qubits are named beside declared ones, as in a calibration.
    allows_hardware: bool,
    /// How many blocks are open.
    depth: usize,
    /// In a subroutine, how many blocks deep its body is: it sees what is declared from
    /// there on, and not the qubits and bits of the program.
    frame: Option<usize>,
    qubit_count: u32,
    has_hardware_qubits: bool,
    /// The element of each qubit, by its number, where the device says which.
    // `Rc`: a copy of the converter shares the list rather than copying it.
    names: Rc<[String]>,
    /// Whether a qubit or bit that is not in a register takes an index of its own, 0 or -1.
    scalar_index: bool,
    /// Counts the qubits that are named: a register is as many as it has.
    work: Work,
}

/// A declared qubit, or register of qubits.
#[derive(Debug, Clone, Copy)]
struct Register {
    first: u32,
    /// None for a qubit that is not in a register.
    size: Option<u32>,
}

/// The qubits an argument of a subroutine is given.
#[derive(Debug, Clone)]
pub(crate) struct Argument(Alias);

/// `let name = value;`: another name for qubits or for bits.
#[derive(Debug, Clone)]
struct Alias {
    /// Device elements, or the labels of bits.
    members: Vec<String>,
    is_of_qubits: bool,
    /// Whether it takes an index: an alias of one qubit or bit does not.
    is_register: bool,
    /// Whether it is bits that a block or a subroutine declared, and not another name for some.
    is_declared: bool,
}

impl Registers {
    /// Whether the name is of qubits or of bits that are seen here.
    pub(crate) fn has(&self, name: &str) -> bool {
        self.get_alias(name).is_some() || self.is_declared(name)
    }

    /// Whether the block that is open, or the program if none is, declared the name.
    pub(crate) fn has_here(&self, name: &str) -> bool {
        let is_here = |(depth, declared, _): &(usize, String, Alias)| {
            *depth == self.depth && declared == name
        };
        self.aliases.iter().any(is_here) || (self.depth == 0 && self.is_declared(name))
    }

    /// Whether the name is of bits: declared ones, or an alias of some.
    pub(crate) fn has_bits(&self, name: &str) -> bool {
        match self.get_alias(name) {
            Some(alias) => !alias.is_of_qubits,
            None => self.frame.is_none() && self.bits.contains_key(name),
        }
    }

    /// Whether the program declared qubits or bits of the name, and they are seen here.
    fn is_declared(&self, name: &str) -> bool {
        self.frame.is_none() && (self.qubits.contains_key(name) || self.bits.contains_key(name))
    }

    /// Opens the body of a subroutine, and gives what to leave it with.
    pub(crate) fn enter_subroutine(&mut self) -> Option<usize> {
        self.depth += 1;
        self.frame.replace(self.depth)
    }

    /// Closes the body of a subroutine: `outer` is what entering it gave.
    pub(crate) fn leave_subroutine(&mut self, outer: Option<usize>) {
        self.close_block();
        self.frame = outer;
    }

    /// What an argument of a subroutine that is qubits is given: one qubit if the argument
    /// has no size, and a register of that size if it has one.
    pub(crate) fn get_argument(
        &mut self,
        name: &str,
        size: Option<u32>,
        value: &Expression,
        variables: &Variables,
    ) -> Result<Argument> {
        let alias = self.get_joined(value, variables)?;
        check_argument(name, size, &alias, value.span)?;
        Ok(Argument(alias))
    }

    /// Declares an argument of the subroutine that was entered.
    pub(crate) fn add_argument(&mut self, name: &str, argument: Argument) {
        self.aliases.push((self.depth, name.to_owned(), argument.0));
    }

    /// The device elements of all the arguments given, to check that none is given twice.
    pub(crate) fn get_argument_qubits(arguments: &[Argument]) -> Vec<&String> {
        let mut qubits = Vec::new();
        for argument in arguments {
            qubits.extend(&argument.0.members);
        }
        qubits
    }

    /// One qubit under a name of its own, as the body of a `defcal` has its qubits.
    pub(crate) fn get_qubit_argument(qubit: &str) -> Argument {
        Argument(Alias {
            members: vec![qubit.to_owned()],
            is_of_qubits: true,
            is_register: false,
            is_declared: false,
        })
    }

    /// Says whether hardware qubits may be named beside declared ones, and returns what was
    /// said before: a calibration names them whatever the program declares.
    pub(crate) fn set_allows_hardware(&mut self, allows_hardware: bool) -> bool {
        std::mem::replace(&mut self.allows_hardware, allows_hardware)
    }

    /// Whether a block is open.
    pub(crate) fn is_in_block(&self) -> bool {
        self.depth > 0
    }

    /// Begins a block, whose aliases and bits end with it.
    pub(crate) fn open_block(&mut self) {
        self.depth += 1;
    }

    /// The aliases a block declared end with it.
    pub(crate) fn close_block(&mut self) {
        let depth = self.depth;
        self.aliases.retain(|(declared, ..)| *declared < depth);
        self.depth = depth.saturating_sub(1);
    }

    /// Declares `let target = value;`, where the value is a qubit, a bit, a register, a part
    /// of one, or several of these joined by `++`.
    pub(crate) fn add_alias(
        &mut self,
        target: &Identifier,
        value: &Expression,
        variables: &Variables,
    ) -> Result<()> {
        let alias = self.get_joined(value, variables)?;
        if has_repeated(alias.members.iter().collect()) {
            let what = if alias.is_of_qubits { "qubit" } else { "bit" };
            let message = format!("the alias '{}' has one {what} twice", target.name);
            return Err(get_error(ErrorKind::InvalidInput, value.span, &message));
        }
        self.aliases.push((self.depth, target.name.clone(), alias));
        Ok(())
    }

    /// The innermost alias of a name that is seen here.
    fn get_alias(&self, name: &str) -> Option<&Alias> {
        let frame = self.frame.unwrap_or(0);
        for (depth, declared, alias) in self.aliases.iter().rev() {
            if *depth >= frame && declared == name {
                return Some(alias);
            }
        }
        None
    }

    /// The error for qubits or bits of the program that are named in a subroutine, and for
    /// bits of a `cal` that are named outside a calibration.
    fn get_unseen(&self, identifier: &Identifier) -> Option<rfqontrol_error::Error> {
        let name = &identifier.name;
        if self.bits_of_calibration.contains(name) && !self.allows_hardware {
            let message =
                format!("'{name}' is declared in a 'cal', and is seen in a calibration alone");
            return Some(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        }
        let is_unseen = self.frame.is_some()
            && self.get_alias(name).is_none()
            && (self.qubits.contains_key(name) || self.bits.contains_key(name));
        if !is_unseen {
            return None;
        }
        let message = format!(
            "'{name}' is not seen here: a subroutine sees its arguments and the constants of \
             the program"
        );
        Some(get_error(
            ErrorKind::InvalidInput,
            identifier.span,
            &message,
        ))
    }

    /// What the value of an alias names.
    fn get_joined(&mut self, expression: &Expression, variables: &Variables) -> Result<Alias> {
        let span = expression.span;
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        match &expression.kind {
            ExpressionKind::Identifier { name } => {
                let identifier = Identifier {
                    span,
                    name: name.clone(),
                };
                self.get_named(&Operand::Identifier(identifier), variables)
            }
            ExpressionKind::IndexExpression { collection, index } => {
                let ExpressionKind::Identifier { name } = &collection.kind else {
                    return self.get_joined_part(span, collection, index, variables);
                };
                let name = Identifier {
                    span: collection.span,
                    name: name.clone(),
                };
                let indexed = IndexedIdentifier {
                    span,
                    name,
                    indices: vec![index.clone()],
                };
                self.get_named(&Operand::IndexedIdentifier(indexed), variables)
            }
            ExpressionKind::Concatenation { lhs, rhs } => {
                let mut joined = self.get_joined(lhs, variables)?;
                let other = self.get_joined(rhs, variables)?;
                if joined.is_of_qubits != other.is_of_qubits {
                    return Err(invalid("qubits are joined with qubits, and bits with bits"));
                }
                joined.members.extend(other.members);
                joined.is_register = true;
                Ok(joined)
            }
            _ => Err(invalid(
                "an alias is of qubits or of bits: a register, a part of one, or several \
                 joined by '++'",
            )),
        }
    }

    /// What an index names of what the rest of the value of an alias names.
    fn get_joined_part(
        &mut self,
        span: Span,
        collection: &Expression,
        index: &IndexElement,
        variables: &Variables,
    ) -> Result<Alias> {
        let whole = self.get_joined(collection, variables)?;
        let size = u32::try_from(whole.members.len()).unwrap_or(u32::MAX);
        let numbers = get_selected(None, span, index, size, variables)?;
        let get_member = |number: &u32| whole.members[*number as usize].clone();
        Ok(Alias {
            members: numbers.iter().map(get_member).collect(),
            is_of_qubits: whole.is_of_qubits,
            is_register: !is_one_member(index),
            is_declared: false,
        })
    }

    /// What a name, with its index if it has one, is an alias of.
    fn get_named(&mut self, operand: &Operand, variables: &Variables) -> Result<Alias> {
        let (identifier, _) = get_parts(operand);
        if let Some(unseen) = self.get_unseen(identifier) {
            return Err(unseen);
        }
        let is_of_qubits = self.get_is_of_qubits(identifier)?;
        let is_register = self.is_named_register(operand, is_of_qubits);
        let members = if is_of_qubits {
            self.get_qubits(operand, variables)?
        } else {
            self.get_bits(operand, variables)?
        };
        Ok(Alias {
            members,
            is_of_qubits,
            is_register,
            is_declared: false,
        })
    }

    /// Whether a name is of qubits, and not of bits.
    fn get_is_of_qubits(&self, identifier: &Identifier) -> Result<bool> {
        let name = &identifier.name;
        if let Some(alias) = self.get_alias(name) {
            return Ok(alias.is_of_qubits);
        }
        if self.bits.contains_key(name) {
            return Ok(false);
        }
        if self.qubits.contains_key(name) || name.starts_with(HARDWARE_PREFIX) {
            return Ok(true);
        }
        let message = format!("'{name}' is not a declared qubit or bit");
        let error = get_error(ErrorKind::InvalidInput, identifier.span, &message);
        let name = name.clone();
        Err(error.with_detail(Detail::UndeclaredQubit { name }))
    }

    /// Whether an operand of the value of an alias names a register, and not one member.
    fn is_named_register(&self, operand: &Operand, is_of_qubits: bool) -> bool {
        let (identifier, indexed) = get_parts(operand);
        let name = &identifier.name;
        if let Some(indexed) = indexed {
            return match indexed.indices.as_slice() {
                [index] => !is_one_member(index),
                _ => true,
            };
        }
        match self.get_alias(name) {
            Some(alias) => alias.is_register,
            None if is_of_qubits => {
                let register = self.qubits.get(name);
                register.is_some_and(|register| register.size.is_some())
            }
            None => self.bits.get(name).is_some_and(Option::is_some),
        }
    }

    /// The members of an alias that an operand names.
    fn get_aliased(alias: &Alias, operand: &Operand, variables: &Variables) -> Result<Vec<String>> {
        let size = u32::try_from(alias.members.len()).unwrap_or(u32::MAX);
        let size = alias.is_register.then_some(size);
        let numbers = get_members(operand, size, variables).map_err(|error| {
            if alias.is_of_qubits {
                error
            } else {
                mark_as_of_bits(error)
            }
        })?;
        let get_member = |number: &u32| alias.members[*number as usize].clone();
        Ok(numbers.iter().map(get_member).collect())
    }

    /// Declares a qubit, or a register of qubits.
    pub(crate) fn add_qubits(
        &mut self,
        identifier: &Identifier,
        size: Option<&Expression>,
        variables: &Variables,
    ) -> Result<()> {
        if self.has_hardware_qubits && self.names.is_empty() {
            return Err(get_mixed_error(identifier.span));
        }
        let size = get_size(size, variables)?;
        let register = Register {
            first: self.qubit_count,
            size,
        };
        self.qubit_count += size.unwrap_or(1);
        self.qubits.insert(identifier.name.clone(), register);
        Ok(())
    }

    /// Declares a bit, or a register of bits. One that a block or a subroutine declares ends
    /// with it, and is returned under its name as one of the program is; if bits of that name
    /// are in use where it is declared, as in a subroutine that calls itself, it is returned
    /// under the name and a number: `c#2`.
    pub(crate) fn add_bits(
        &mut self,
        identifier: &Identifier,
        size: Option<&Expression>,
        variables: &Variables,
    ) -> Result<()> {
        let size = get_size(size, variables)?;
        let name = &identifier.name;
        if self.depth == 0 {
            self.bits.insert(name.clone(), size);
            // Hardware qubits are allowed in a calibration alone.
            if self.allows_hardware {
                self.bits_of_calibration.insert(name.clone());
            }
            return Ok(());
        }
        self.add_bits_here(name, size);
        Ok(())
    }

    /// Declares bits of a block or a subroutine, one or a register of that size, and returns
    /// their labels.
    pub(crate) fn add_bits_here(&mut self, name: &str, size: Option<u32>) -> Vec<String> {
        let label = self.get_free_label(name);
        let members = match size {
            None => vec![label],
            Some(size) => (0..size)
                .map(|number| format!("{label}[{number}]"))
                .collect(),
        };
        let alias = Alias {
            members: members.clone(),
            is_of_qubits: false,
            is_register: size.is_some(),
            is_declared: true,
        };
        self.aliases.push((self.depth, name.to_owned(), alias));
        members
    }

    /// The label of new bits of a name: the name, or the name and a number where bits of it
    /// are in use.
    fn get_free_label(&self, name: &str) -> String {
        let is_same =
            |(_, declared, alias): &&(usize, String, Alias)| declared == name && alias.is_declared;
        let others = self.aliases.iter().filter(is_same).count();
        let others = others + usize::from(self.bits.contains_key(name));
        match others {
            0 => name.to_owned(),
            others => format!("{name}#{}", others + 1),
        }
    }

    /// Whether a label is of a bit that is declared: of the program, or of a block that is
    /// open.
    pub(crate) fn has_bit_label(&self, label: &str) -> bool {
        let name = label.split_once('[').map_or(label, |(name, _)| name);
        let is_of_block = |(_, _, alias): &(usize, String, Alias)| {
            alias.is_declared && alias.members.iter().any(|member| member == label)
        };
        self.bits.contains_key(name) || self.aliases.iter().any(is_of_block)
    }

    /// Whether the bits an operand names are several, or may be: a register, or a part of
    /// one that is not one bit of it.
    pub(crate) fn is_register(&self, operand: &Operand) -> bool {
        let (identifier, indexed) = get_parts(operand);
        if let Some(indexed) = indexed {
            return !indexed.indices.last().is_some_and(is_one_member);
        }
        match self.get_alias(&identifier.name) {
            Some(alias) => alias.is_register,
            None => self.bits.get(&identifier.name).is_some_and(Option::is_some),
        }
    }

    /// Says which element each qubit is, by its number; with none, qubit `n` is `q<n>`.
    pub(crate) fn set_names(&mut self, names: &[String]) {
        self.names = names.into();
    }

    /// Has a qubit or bit that is not in a register take an index of its own.
    pub(crate) fn set_scalar_index(&mut self, scalar_index: bool) {
        self.scalar_index = scalar_index;
    }

    /// The element of a qubit's number.
    pub(crate) fn get_element(&self, number: u32, span: Span) -> Result<String> {
        if self.names.is_empty() {
            return Ok(format!("q{number}"));
        }
        if let Ok(index) = usize::try_from(number)
            && let Some(name) = self.names.get(index)
        {
            return Ok(name.clone());
        }
        let message = format!(
            "the program uses qubit {number}, and the device has {} qubits, from 0",
            self.names.len()
        );
        let detail = Detail::QubitNotOnDevice {
            number: u64::from(number),
            device_qubits: self.names.len() as u64,
        };
        Err(get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail))
    }

    /// The elements of the qubits of a program of these statements: as many as it
    /// declares, or as reach its highest hardware qubit.
    pub(crate) fn get_program_qubits(&self, statements: &[&Statement]) -> Vec<String> {
        let mut declared = 0_u32;
        let mut hardware = 0_u32;
        for statement in statements {
            if let StatementKind::QubitDeclaration { size, .. } = &statement.kind {
                declared = declared.saturating_add(get_declared_count(size.as_ref()));
            }
            let operands = get_named_operands(statement);
            for number in operands.iter().filter_map(rules::get_hardware_number) {
                hardware = hardware.max(number.saturating_add(1));
            }
        }
        let count = declared.max(hardware);
        let count = match self.names.len() {
            0 => count,
            names => count.min(u32::try_from(names).unwrap_or(u32::MAX)),
        };
        self.get_first_elements(count.min(MAX_NAMED))
    }

    /// The elements of the qubits 0 to `count - 1`.
    fn get_first_elements(&self, count: u32) -> Vec<String> {
        let mut elements = Vec::new();
        for number in 0..count {
            if let Some(name) = self.names.get(number as usize) {
                elements.push(name.clone());
            } else if self.names.is_empty() {
                elements.push(format!("q{number}"));
            }
        }
        elements
    }

    /// Registers that count the qubits they are asked for with `work`.
    pub(super) fn counting(work: Work) -> Self {
        Self {
            work,
            ..Self::default()
        }
    }

    /// The qubits an operand names.
    pub(crate) fn get_qubits(
        &mut self,
        operand: &Operand,
        variables: &Variables,
    ) -> Result<Vec<String>> {
        let qubits = self.find_qubits(operand, variables)?;
        self.work.spend(qubits.len() as u64, operand.get_span())?;
        Ok(qubits)
    }

    /// The elements that an operand names: a hardware qubit, or what is declared or aliased.
    fn find_qubits(&mut self, operand: &Operand, variables: &Variables) -> Result<Vec<String>> {
        let (identifier, _) = get_parts(operand);
        let name = &identifier.name;
        if let Some(number) = name.strip_prefix(HARDWARE_PREFIX) {
            return self.find_hardware_qubit(operand, number);
        }
        if let Some(alias) = self.get_alias(name).filter(|alias| alias.is_of_qubits) {
            return Self::get_aliased(alias, operand, variables);
        }
        if let Some(unseen) = self.get_unseen(identifier) {
            return Err(unseen);
        }
        let Some(&register) = self.qubits.get(name) else {
            return Err(self.get_undeclared_qubit(identifier));
        };
        self.get_register_elements(register, operand, variables)
    }

    /// The element of `$number`.
    fn find_hardware_qubit(&mut self, operand: &Operand, number: &str) -> Result<Vec<String>> {
        let (identifier, indexed) = get_parts(operand);
        let name = &identifier.name;
        // Where the device numbers the qubits, `$i` and declared ones are the same.
        if self.names.is_empty() && !self.qubits.is_empty() && !self.allows_hardware {
            return Err(get_mixed_error(identifier.span));
        }
        if indexed.is_some() || number.parse::<u32>().is_err() {
            let message = format!("'{name}' is not a hardware qubit; one is written $0, $1, ...");
            return Err(get_error(
                ErrorKind::InvalidInput,
                operand.get_span(),
                &message,
            ));
        }
        // A calibration names them whatever the program declares.
        self.has_hardware_qubits |= !self.allows_hardware;
        let number = number.parse().unwrap_or_default();
        Ok(vec![self.get_element(number, operand.get_span())?])
    }

    /// The error for a name that no qubits were declared under.
    fn get_undeclared_qubit(&self, identifier: &Identifier) -> rfqontrol_error::Error {
        let name = &identifier.name;
        if self.has_bits(name) {
            let message = format!("'{name}' is a bit, not a qubit");
            return get_error(ErrorKind::InvalidInput, identifier.span, &message);
        }
        let message = format!("'{name}' is not a declared qubit");
        let error = get_error(ErrorKind::InvalidInput, identifier.span, &message);
        error.with_detail(Detail::UndeclaredQubit { name: name.clone() })
    }

    /// The elements of the qubits of a declared register that an operand names.
    fn get_register_elements(
        &self,
        register: Register,
        operand: &Operand,
        variables: &Variables,
    ) -> Result<Vec<String>> {
        let numbers = if register.size.is_none() && self.is_own_index(operand, variables)? {
            vec![0]
        } else {
            get_members(operand, register.size, variables)?
        };
        let span = operand.get_span();
        numbers
            .iter()
            .map(|number| self.get_element(register.first + number, span))
            .collect()
    }

    /// Whether an operand's index names the one qubit or bit that is not in a register
    /// itself, where the device has it take that index.
    fn is_own_index(&self, operand: &Operand, variables: &Variables) -> Result<bool> {
        let (true, (_, Some(indexed))) = (self.scalar_index, get_parts(operand)) else {
            return Ok(false);
        };
        let [IndexElement::Items(items)] = indexed.indices.as_slice() else {
            return Ok(false);
        };
        let [IndexItem::Expression(expression)] = items.as_slice() else {
            return Ok(false);
        };
        Ok(matches!(variables.get_integer(expression)?, 0 | -1))
    }

    /// The labels the bits of an operand are returned under: `c`, or `c[0]` in a register.
    pub(crate) fn get_bits(&self, operand: &Operand, variables: &Variables) -> Result<Vec<String>> {
        let bits = self.find_bits(operand, variables)?;
        self.work.spend(bits.len() as u64, operand.get_span())?;
        Ok(bits)
    }

    /// The labels that an operand of bits names, whether they are declared or aliased.
    fn find_bits(&self, operand: &Operand, variables: &Variables) -> Result<Vec<String>> {
        let (identifier, _) = get_parts(operand);
        let name = &identifier.name;
        if let Some(alias) = self.get_alias(name).filter(|alias| !alias.is_of_qubits) {
            return Self::get_aliased(alias, operand, variables);
        }
        if let Some(unseen) = self.get_unseen(identifier) {
            return Err(unseen);
        }
        let Some(size) = self.bits.get(name) else {
            return Err(self.get_undeclared_bit(identifier));
        };
        if size.is_none() {
            if !self.is_own_index(operand, variables)? {
                get_members(operand, None, variables).map_err(mark_as_of_bits)?;
            }
            return Ok(vec![name.clone()]);
        }
        let numbers = get_members(operand, *size, variables).map_err(mark_as_of_bits)?;
        Ok(numbers
            .iter()
            .map(|number| format!("{name}[{number}]"))
            .collect())
    }

    /// The error for a name that no bits were declared under.
    fn get_undeclared_bit(&self, identifier: &Identifier) -> rfqontrol_error::Error {
        let name = &identifier.name;
        if self.has(name) {
            let message = format!("'{name}' is a qubit, not a bit");
            return get_error(ErrorKind::InvalidInput, identifier.span, &message);
        }
        let message = format!("'{name}' is not a declared bit");
        let error = get_error(ErrorKind::InvalidInput, identifier.span, &message);
        error.with_detail(Detail::UndeclaredBit {
            name: name.clone(),
            of_capture: false,
        })
    }
}

/// Whether one of the qubits or bits is there twice.
pub(super) fn has_repeated(mut members: Vec<&String>) -> bool {
    members.sort_unstable();
    members.windows(2).any(|pair| pair[0] == pair[1])
}

/// Refuses an argument of a subroutine that is not the one qubit, or the register of `size`
/// different ones, that it takes. `span` is where what it is given is.
fn check_argument(name: &str, size: Option<u32>, alias: &Alias, span: Span) -> Result<()> {
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
    if !alias.is_of_qubits {
        return Err(invalid(&format!("'{name}' is given qubits, not bits")));
    }
    let given = alias.members.len();
    match size {
        None if alias.is_register => {
            let message = format!("'{name}' is given one qubit, not a register");
            return Err(invalid(&message));
        }
        Some(size) if !alias.is_register || given != size as usize => {
            let what = if alias.is_register {
                format!("one of {given}")
            } else {
                "one qubit".to_owned()
            };
            let message = format!("'{name}' is given a register of {size} qubits, not {what}");
            return Err(invalid(&message));
        }
        _ => {}
    }
    if has_repeated(alias.members.iter().collect()) {
        return Err(invalid(&format!("'{name}' is given one qubit twice")));
    }
    Ok(())
}

/// How many qubits a declaration counts for before anything is worked out: its size where
/// that is written as a number, and else 1.
fn get_declared_count(size: Option<&Expression>) -> u32 {
    let Some(size) = size else {
        return 1;
    };
    match &size.kind {
        ExpressionKind::IntegerLiteral { value } => u32::try_from(*value).unwrap_or(0),
        _ => 1,
    }
}

/// The qubits that a statement names as its operands.
fn get_named_operands(statement: &Statement) -> &[Operand] {
    match &statement.kind {
        StatementKind::QuantumGate { qubits, .. }
        | StatementKind::QuantumBarrier { qubits }
        | StatementKind::DelayInstruction { qubits, .. } => qubits,
        StatementKind::QuantumReset { qubits } => std::slice::from_ref(qubits),
        StatementKind::QuantumMeasurementStatement { measure, .. }
        | StatementKind::ClassicalDeclaration {
            init_expression: Some(ast::Value::Measurement(measure)),
            ..
        } => match measure {
            ast::Measurement::QuantumMeasurement(measure) => std::slice::from_ref(&measure.qubit),
            ast::Measurement::QuantumCallExpression(call) => &call.qubits,
        },
        _ => &[],
    }
}

/// The same error, of an index into bits or of a bit.
fn mark_as_of_bits(mut error: rfqontrol_error::Error) -> rfqontrol_error::Error {
    if let Some(
        Detail::IndexOutOfRange { is_of_bits, .. } | Detail::NotARegister { is_of_bits, .. },
    ) = error.detail.as_deref_mut()
    {
        *is_of_bits = true;
    }
    error
}

/// The error of a program that mixes declared and hardware qubits.
fn get_mixed_error(span: Span) -> rfqontrol_error::Error {
    let message = "a program has declared qubits or hardware qubits, not both";
    get_error(ErrorKind::InvalidInput, span, message)
}

/// The name of an operand, and the operand again if it has indexes.
fn get_parts(operand: &Operand) -> (&Identifier, Option<&IndexedIdentifier>) {
    match operand {
        Operand::Identifier(identifier) => (identifier, None),
        Operand::IndexedIdentifier(indexed) => (&indexed.name, Some(indexed)),
    }
}

/// How many qubits or bits a declaration makes; none when it has no size.
fn get_size(size: Option<&Expression>, variables: &Variables) -> Result<Option<u32>> {
    let Some(size) = size else {
        return Ok(None);
    };
    let count = variables.get_integer(size)?;
    match u32::try_from(count) {
        Ok(count) if (1..=MAX_SIZE).contains(&count) => Ok(Some(count)),
        _ => {
            let message = format!("a size is between 1 and {MAX_SIZE}, not {count}");
            Err(get_error(ErrorKind::InvalidInput, size.span, &message))
        }
    }
}

/// Which members of a register of `size` an operand names, each once: all of them when it has
/// no index. A qubit or bit that is not in a register is the member 0 and takes no index.
fn get_members(operand: &Operand, size: Option<u32>, variables: &Variables) -> Result<Vec<u32>> {
    let (identifier, indexed) = get_parts(operand);
    let name = &identifier.name;
    let (Some(indexed), Some(size)) = (indexed, size) else {
        if indexed.is_some() {
            let message = format!("'{name}' is not a register and takes no index");
            let detail = Detail::NotARegister {
                name: name.clone(),
                is_of_bits: false,
                of_capture: false,
            };
            let error = get_error(ErrorKind::InvalidInput, operand.get_span(), &message);
            return Err(error.with_detail(detail));
        }
        return Ok((0..size.unwrap_or(1)).collect());
    };
    let [index] = indexed.indices.as_slice() else {
        let message = "a register takes one index";
        return Err(get_error(ErrorKind::InvalidInput, indexed.span, message));
    };
    get_selected(Some(name), indexed.span, index, size, variables)
}

/// Whether an index names one member, not a register of them: `[2]`, not `[2:2]` or `[{2}]`.
fn is_one_member(index: &IndexElement) -> bool {
    match index {
        IndexElement::Items(items) => matches!(items.as_slice(), [IndexItem::Expression(_)]),
        IndexElement::DiscreteSet(_) => false,
    }
}

/// Which members of a register of `size` an index names, each once. The register has a name
/// unless it is part of the value of an alias, and `span` is where it is, with its index.
fn get_selected(
    name: Option<&str>,
    span: Span,
    index: &IndexElement,
    size: u32,
    variables: &Variables,
) -> Result<Vec<u32>> {
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
    let members = match index {
        IndexElement::DiscreteSet(set) => set
            .values
            .iter()
            .map(|value| get_member(name, size, value, variables))
            .collect::<Result<Vec<_>>>()?,
        IndexElement::Items(items) => match items.as_slice() {
            [IndexItem::Expression(value)] => vec![get_member(name, size, value, variables)?],
            [IndexItem::RangeDefinition(range)] => get_range_members(range, name, size, variables)?,
            _ => return Err(invalid("a register takes one index")),
        },
    };
    if members.is_empty() {
        let called = get_called(name);
        let message = format!("the range names no member of {called}");
        return Err(invalid(&message));
    }
    let mut seen = members.clone();
    seen.sort_unstable();
    if let Some(pair) = seen.windows(2).find(|pair| pair[0] == pair[1]) {
        let message = match name {
            Some(name) => format!("'{name}[{}]' is named twice", pair[0]),
            None => format!("member {} of the alias is named twice", pair[0]),
        };
        return Err(invalid(&message));
    }
    Ok(members)
}

/// What a register, or the value of an alias that has no name, is called in an error.
fn get_called(name: Option<&str>) -> String {
    match name {
        Some(name) => format!("'{name}'"),
        None => "the alias".to_owned(),
    }
}

/// The member of a register of `size` that one index names.
fn get_member(
    name: Option<&str>,
    size: u32,
    index: &Expression,
    variables: &Variables,
) -> Result<u32> {
    let number = variables.get_integer(index)?;
    // A negative index counts from the end.
    let member = if number < 0 {
        number + i64::from(size)
    } else {
        number
    };
    if let Ok(member) = u32::try_from(member)
        && member < size
    {
        return Ok(member);
    }
    let called = get_called(name);
    let message = format!("{called} has {size} members; there is no {number}");
    let detail = Detail::IndexOutOfRange {
        name: name.map(ToString::to_string),
        is_of_bits: false,
        size: u64::from(size),
        index: number,
        of_capture: false,
    };
    Err(get_error(ErrorKind::InvalidInput, index.span, &message).with_detail(detail))
}

/// The members `start:end` or `start:step:end` names, both ends included.
fn get_range_members(
    range: &RangeDefinition,
    name: Option<&str>,
    size: u32,
    variables: &Variables,
) -> Result<Vec<u32>> {
    let step = match &range.step {
        Some(step) => variables.get_integer(step)?,
        None => 1,
    };
    if step == 0 {
        let message = "the step of a range is not zero";
        return Err(get_error(ErrorKind::InvalidInput, range.span, message));
    }
    let (first, last) = if step > 0 {
        (0, size - 1)
    } else {
        (size - 1, 0)
    };
    let start = match &range.start {
        Some(start) => get_member(name, size, start, variables)?,
        None => first,
    };
    let end = match &range.end {
        Some(end) => get_member(name, size, end, variables)?,
        None => last,
    };
    let mut members = Vec::new();
    let mut member = i64::from(start);
    while (step > 0 && member <= i64::from(end)) || (step < 0 && member >= i64::from(end)) {
        members.push(u32::try_from(member).expect("between two members of the register"));
        member = member.saturating_add(step);
    }
    Ok(members)
}
