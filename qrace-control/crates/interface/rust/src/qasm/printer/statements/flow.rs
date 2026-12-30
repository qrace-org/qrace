// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Control flow: conditions, loops, switches and returns.

use crate::qasm::ast::{
    ClassicalType, CompoundStatement, Expression, Identifier, SetDeclaration, Statement, Value,
};
use crate::qasm::printer::Printer;

impl Printer {
    /// `if (condition) { ... } else { ... }`, without the `else` if it has no statements and no
    /// comment.
    pub(super) fn write_if(
        &mut self,
        condition: &Expression,
        if_block: &[Statement],
        else_block: &[Statement],
    ) {
        self.write_condition("if", condition);
        self.write_block(if_block);
        self.layout.begin_else(if_block);
        if !else_block.is_empty() || self.layout.has_comment_in_else() {
            self.write(" else ");
            self.write_block(else_block);
        }
    }

    /// `while (condition) { ... }`
    pub(super) fn write_while(&mut self, condition: &Expression, block: &[Statement]) {
        self.write_condition("while", condition);
        self.write_block(block);
    }

    /// `for type name in values { ... }`
    pub(super) fn write_for(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        set_declaration: &SetDeclaration,
        block: &[Statement],
    ) {
        self.write("for ");
        self.write_type(classical_type);
        self.write(&format!(" {} in ", identifier.name));
        match set_declaration {
            SetDeclaration::RangeDefinition(range) => {
                self.write("[");
                self.write_range(range);
                self.write("]");
            }
            SetDeclaration::DiscreteSet(set) => self.write_discrete_set(set),
            SetDeclaration::Expression(expression) => self.write_expression(expression),
        }
        self.write(" ");
        self.write_block(block);
    }

    /// `switch (target) { case values { ... } default { ... } }`, a case a block.
    pub(super) fn write_switch(
        &mut self,
        target: &Expression,
        cases: &[(Vec<Expression>, CompoundStatement)],
        default: Option<&CompoundStatement>,
    ) {
        self.write_condition("switch", target);
        if cases.is_empty() && default.is_none() {
            return self.write_block(&[]);
        }
        self.write("{\n");
        self.depth += 1;
        let first_case = self.layout.find_next_case();
        self.open_brace(first_case.map(|index| index - 1));
        for (values, body) in cases {
            self.start_case();
            self.write("case ");
            self.write_expressions(values);
            self.write(" ");
            self.write_case_block(body);
        }
        if let Some(body) = default {
            self.start_case();
            self.write("default ");
            self.write_case_block(body);
        }
        self.close_brace(self.layout.find_next_token());
        self.depth -= 1;
        self.write_indent();
        self.write("}");
    }

    fn start_case(&mut self) {
        let case = self.layout.find_next_case();
        self.start_line(case.and_then(|index| self.layout.get_token_place(index)));
        self.write_indent();
    }

    fn write_case_block(&mut self, body: &CompoundStatement) {
        self.write_block(&body.statements);
        self.end_line(self.layout.get_block_end());
    }

    /// `return;` or `return value;`
    pub(super) fn write_return(&mut self, value: Option<&Value>) {
        self.write("return");
        if let Some(value) = value {
            self.write(" ");
            self.write_value(value);
        }
        self.write(";");
    }

    /// `keyword (condition) `, before a block.
    fn write_condition(&mut self, keyword: &str, condition: &Expression) {
        self.write(keyword);
        self.write(" (");
        self.write_expression(condition);
        self.write(") ");
    }
}
