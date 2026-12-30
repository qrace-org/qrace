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

//! What a program has anywhere in it, in its loops, branches and definitions too.

use qrace_control::qasm::ast::{Statement, StatementKind};

/// Whether one of some statements is a `cal` or a `defcal`, or has one in its blocks.
pub(crate) fn has_calibration(statements: &[Statement]) -> bool {
    statements.iter().any(|statement| {
        let is_calibration = matches!(
            statement.kind,
            StatementKind::CalibrationStatement { .. }
                | StatementKind::CalibrationDefinition { .. }
        );
        is_calibration || get_blocks(statement).into_iter().any(has_calibration)
    })
}

/// Whether one of some statements is an `end`, or has one in its blocks.
pub(crate) fn has_end(statements: &[Statement]) -> bool {
    statements.iter().any(|statement| {
        let is_end = matches!(statement.kind, StatementKind::EndStatement);
        is_end || get_blocks(statement).into_iter().any(has_end)
    })
}

/// The blocks of statements in a statement.
fn get_blocks(statement: &Statement) -> Vec<&[Statement]> {
    match &statement.kind {
        StatementKind::CompoundStatement { statements } => vec![statements],
        StatementKind::QuantumGateDefinition { body, .. }
        | StatementKind::SubroutineDefinition { body, .. }
        | StatementKind::Box { body, .. } => vec![body],
        StatementKind::WhileLoop { block, .. } | StatementKind::ForInLoop { block, .. } => {
            vec![block]
        }
        StatementKind::BranchingStatement {
            if_block,
            else_block,
            ..
        } => vec![if_block, else_block],
        StatementKind::SwitchStatement { cases, default, .. } => {
            let mut blocks: Vec<&[Statement]> = Vec::new();
            for (_, block) in cases {
                blocks.push(&block.statements);
            }
            if let Some(block) = default {
                blocks.push(&block.statements);
            }
            blocks
        }
        _ => Vec::new(),
    }
}
