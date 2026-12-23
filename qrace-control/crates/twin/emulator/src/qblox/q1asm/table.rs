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

//! Every instruction of Q1ASM: what it takes, and what it is assembled to.
//!
//! Written by `tests/reference/q1asm_table.py` from what the assembler of qblox-instruments
//! 1.4.2 says of itself. Do not edit: change the script and run it again.

use super::{Definition, Emit, Form, Kind, Parameter, Value};

#[rustfmt::skip]
pub(super) static DEFINITIONS: &[Definition] = &[
    Definition {
        mnemonic: "acquire",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire", position: 2, field: "seq_bin_idx_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire", position: 2, field: "seq_bin_idx_imm", min: 0, max: 16777215, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "acquire_digital",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_digital", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_digital", position: 2, field: "seq_bin_idx_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_digital", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_digital", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_digital", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_digital", position: 2, field: "seq_bin_idx_imm", min: 0, max: 16777215, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_digital", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_digital", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "acquire_timetags",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_timetags", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_timetags", position: 2, field: "seq_bin_idx_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_timetags", position: 3, field: "seq_window_en_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_timetags", position: 4, field: "seq_fine_acq_delay_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_timetags", position: 5, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_timetags", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3), Value::Argument(4)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_timetags", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_timetags", position: 2, field: "seq_bin_idx_imm", min: 0, max: 16777215, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_timetags", position: 3, field: "seq_window_en_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_timetags", position: 4, field: "seq_fine_acq_delay_imm", min: 0, max: 2047, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_timetags", position: 5, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_timetags", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3), Value::Argument(4)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "acquire_ttl",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_ttl", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_ttl", position: 2, field: "seq_bin_idx_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_ttl", position: 3, field: "seq_ttl_en_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_ttl", position: 4, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_ttl", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_ttl", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_ttl", position: 2, field: "seq_bin_idx_imm", min: 0, max: 16777215, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_ttl", position: 3, field: "seq_ttl_en_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_ttl", position: 4, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_ttl", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "acquire_weighed",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighed", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_weighed", position: 2, field: "seq_bin_idx_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_weighed", position: 3, field: "seq_weight_idx0_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_weighed", position: 4, field: "seq_weight_idx1_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighed", position: 5, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_weighed", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3), Value::Argument(4)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighed", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighed", position: 2, field: "seq_bin_idx_imm", min: 0, max: 16777215, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighed", position: 3, field: "seq_weight_idx0_imm", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighed", position: 4, field: "seq_weight_idx1_imm", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighed", position: 5, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_weighed", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3), Value::Argument(4)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "acquire_weighted",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighted", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_weighted", position: 2, field: "seq_bin_idx_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_weighted", position: 3, field: "seq_weight_idx0_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "acquire_weighted", position: 4, field: "seq_weight_idx1_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighted", position: 5, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_weighed", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3), Value::Argument(4)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighted", position: 1, field: "seq_acq_idx_imm", min: 0, max: 31, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighted", position: 2, field: "seq_bin_idx_imm", min: 0, max: 16777215, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighted", position: 3, field: "seq_weight_idx0_imm", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighted", position: 4, field: "seq_weight_idx1_imm", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "acquire_weighted", position: 5, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "acquire_weighed", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3), Value::Argument(4)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "add",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "add", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "add", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "add", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "add", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "add", position: 1, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "add", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "add", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "add", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "add", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "add", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "add", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "add", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "and",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "and", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "and", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "and", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "and", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "and", position: 1, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "and", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "and", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "and", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "and", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "and", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "and", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "and", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "asl",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "asl", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asl", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asl", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asl", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "asl", position: 1, field: "alu_rgt_s_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asl", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asl", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asl", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "asl", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "asl", position: 2, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asl", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asl", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "asr",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "asr", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asr", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asr", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asr", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "asr", position: 1, field: "alu_rgt_s_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asr", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asr", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asr", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "asr", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "asr", position: 2, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "asr", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asr", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "cmp",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "cmp", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "cmp", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "cmp", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "cmp", position: 1, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "cmp", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "cmp", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "cmp", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "cmp", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "cmp", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_acq_iq_id",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_acq_iq_id", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_iq_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x41), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_iq_id", position: 1, field: "seq_fb_id_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_iq_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x41), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_acq_iq_shift",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_acq_iq_shift", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_iq_shift", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x5c), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_iq_shift", position: 1, field: "seq_fb_iq_shift_imm", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_iq_shift", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x5c), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_acq_tb_cfg",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_acq_tb_cfg", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_cfg", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x42), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_cfg", position: 1, field: "seq_fb_wc_imm", min: 0, max: 3, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_cfg", position: 2, field: "seq_fb_shift_imm", min: 0, max: 1023, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_cfg", position: 3, field: "seq_fb_len_imm", min: 0, max: 127, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_cfg", position: 4, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x42), Value::Packed { base: 0x0, parts: &[(0, 0), (1, 16), (2, 8)] }, Value::Argument(3)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_acq_tb_extra",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_acq_tb_extra", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_extra", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x43), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_extra", position: 1, field: "seq_fb_extra_vld_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_extra", position: 2, field: "seq_fb_extra_imm", min: 0, max: 65535, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_extra", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x43), Value::Packed { base: 0x0, parts: &[(0, 16), (1, 0)] }, Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_acq_tb_id",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_acq_tb_id", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x40), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_id", position: 1, field: "seq_fb_id_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x40), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_acq_tb_mock",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_acq_tb_mock", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_mock", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x5d), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_mock", position: 1, field: "seq_fb_mock_en_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_mock", position: 2, field: "seq_fb_mock_vld_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_mock", position: 3, field: "seq_fb_mock_data_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_mock", position: 4, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x5d), Value::Packed { base: 0x0, parts: &[(0, 0), (1, 8), (2, 4)] }, Value::Argument(3)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_acq_tb_valid",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_acq_tb_valid", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_valid", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x5b), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_valid", position: 1, field: "seq_fb_tb_valid_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_acq_tb_valid", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x5b), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_cmd",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_cmd", position: 1, field: "seq_fb_cmd_idx_imm", min: 0, max: 511, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "fb_cmd", position: 2, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_cmd", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_cmd", position: 1, field: "seq_fb_cmd_idx_imm", min: 0, max: 511, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_cmd", position: 2, field: "seq_fb_cmd_val_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_cmd", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_com_cfg",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_com_cfg", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_cfg", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x60), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_com_cfg", position: 1, field: "seq_fb_wc_imm", min: 0, max: 3, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_cfg", position: 2, field: "seq_fb_shift_imm", min: 0, max: 1023, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_cfg", position: 3, field: "seq_fb_len_imm", min: 0, max: 127, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_cfg", position: 4, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x60), Value::Packed { base: 0x0, parts: &[(0, 0), (1, 16), (2, 8)] }, Value::Argument(3)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_com_data",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_com_data", position: 1, field: "seq_fb_xxx_idx_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "fb_com_data", position: 2, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_data", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Packed { base: 0x100, parts: &[(0, 0)] }, Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_com_data", position: 1, field: "seq_fb_xxx_idx_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_data", position: 2, field: "seq_fb_cmd_val_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_data", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Packed { base: 0x100, parts: &[(0, 0)] }, Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_com_extra",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_com_extra", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_extra", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x61), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_com_extra", position: 1, field: "seq_fb_extra_vld_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_extra", position: 2, field: "seq_fb_extra_imm", min: 0, max: 65535, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_com_extra", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x61), Value::Packed { base: 0x0, parts: &[(0, 16), (1, 0)] }, Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_llp_tags_id",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_llp_tags_id", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_llp_tags_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x20), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_llp_tags_id", position: 1, field: "seq_fb_id_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_llp_tags_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x20), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_llp_ttls_id",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_llp_ttls_id", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_llp_ttls_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x21), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_llp_ttls_id", position: 1, field: "seq_fb_id_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_llp_ttls_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x21), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_pop_data",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_pop_data", position: 1, field: "seq_fb_pop_tag_imm", min: 0, max: 65535, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "fb_pop_data", position: 2, field: "seq_fb_pop_value_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_pop_data", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_pull_data",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_pull_data", position: 1, field: "seq_fb_pop_tag_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "fb_pull_data", position: 2, field: "seq_fb_pop_value_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_pull_data", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_tdc_tags_id",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_tdc_tags_id", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_tdc_tags_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x0), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_tdc_tags_id", position: 1, field: "seq_fb_id_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_tdc_tags_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x0), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "fb_tdc_tdelta_id",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "fb_tdc_tdelta_id", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_tdc_tdelta_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x1), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "fb_tdc_tdelta_id", position: 1, field: "seq_fb_id_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "fb_tdc_tdelta_id", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x1), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "illegal",
        forms: &[
            Form {
                parameters: &[
                ],
                emits: &[
                    Emit { mnemonic: "illegal", values: &[] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "ja",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "ja", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "ja", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "ja", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "ja", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jae",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jae", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jae", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jae", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jae", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jb",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jb", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jb", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jb", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jb", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jbe",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jbe", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jbe", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jbe", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jbe", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jg",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jg", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jg", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jg", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jg", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jge",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "cmp", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "cmp", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "jae", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "cmp", values: &[Value::Argument(0), Value::Argument(1)] },
                    Emit { mnemonic: "jae", values: &[Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "cmp", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "cmp", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "jae", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "cmp", values: &[Value::Argument(0), Value::Argument(1)] },
                    Emit { mnemonic: "jae", values: &[Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jge", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jge", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jge", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jge", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jl",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jl", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jl", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jl", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jl", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jle",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jle", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jle", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jle", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jle", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jlt",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "cmp", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "cmp", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "jb", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "cmp", values: &[Value::Argument(0), Value::Argument(1)] },
                    Emit { mnemonic: "jb", values: &[Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "cmp", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "cmp", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "jb", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "cmp", values: &[Value::Argument(0), Value::Argument(1)] },
                    Emit { mnemonic: "jb", values: &[Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jmp",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jmp", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jmp", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jmp", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jmp", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jno",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jno", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jno", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jno", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jno", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jns",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jns", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jns", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jns", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jns", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jnz",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jnz", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jnz", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jnz", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jnz", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jo",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jo", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jo", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jo", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jo", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "js",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "js", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "js", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "js", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "js", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "jz",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "jz", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jz", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "jz", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "jz", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "latch_rst",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "latch_rst", position: 1, field: "seq_cnt_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "latch_rst", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "latch_rst", position: 1, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "latch_rst", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "loop",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "sub", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "jnz", position: 1, field: "ins_adr_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "sub", values: &[Value::Argument(0), Value::Constant(0x1), Value::Argument(0)] },
                    Emit { mnemonic: "jnz", values: &[Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "sub", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "jnz", position: 1, field: "ins_adr_imm", min: 0, max: 16383, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "sub", values: &[Value::Argument(0), Value::Constant(0x1), Value::Argument(0)] },
                    Emit { mnemonic: "jnz", values: &[Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "lsl",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "lsl", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsl", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsl", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asl", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "lsl", position: 1, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsl", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsl", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asl", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "lsl", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "lsl", position: 2, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsl", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "asl", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "lsr",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "lsr", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsr", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsr", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "lsr", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "lsr", position: 1, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsr", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsr", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "lsr", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "lsr", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "lsr", position: 2, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "lsr", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "lsr", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "move",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "move", position: 1, field: "alu_src_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "move", position: 2, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "move", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "move", position: 1, field: "alu_src_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "move", position: 2, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "move", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "muls16",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "muls16", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls16", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls16", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls16", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "muls16", position: 1, field: "alu_rgt_s_imm16", min: -32768, max: 32767, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls16", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls16", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls16", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "muls16", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "muls16", position: 2, field: "alu_rgt_s_imm16", min: -32768, max: 32767, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls16", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls16", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "muls32",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "muls32", position: 1, field: "alu_rgt_s_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32", position: 4, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "muls32", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32", position: 4, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "muls32", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "muls32", position: 2, field: "alu_rgt_s_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32", position: 4, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "muls32h",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "muls32h", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32h", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32h", position: 3, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32h", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "muls32h", position: 1, field: "alu_rgt_s_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32h", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32h", position: 3, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32h", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "muls32h", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "muls32h", position: 2, field: "alu_rgt_s_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32h", position: 3, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32h", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "muls32l",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "muls32l", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32l", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32l", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32l", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "muls32l", position: 1, field: "alu_rgt_s_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32l", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32l", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32l", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "muls32l", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "muls32l", position: 2, field: "alu_rgt_s_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "muls32l", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "muls32l", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "mulu16",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "mulu16", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu16", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu16", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu16", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "mulu16", position: 1, field: "alu_rgt_u_imm16", min: 0, max: 65535, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu16", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu16", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu16", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "mulu16", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "mulu16", position: 2, field: "alu_rgt_u_imm16", min: 0, max: 65535, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu16", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu16", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "mulu32",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "mulu32", position: 1, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 4, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 4, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "mulu32", position: 2, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32", position: 4, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "mulu32h",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "mulu32h", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32h", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32h", position: 3, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32h", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "mulu32h", position: 1, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32h", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32h", position: 3, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32h", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "mulu32h", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "mulu32h", position: 2, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32h", position: 3, field: "alu_dst_h_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32h", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "mulu32l",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "mulu32l", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32l", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32l", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32l", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "mulu32l", position: 1, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32l", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32l", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32l", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "mulu32l", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "mulu32l", position: 2, field: "alu_rgt_u_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "mulu32l", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "mulu32l", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "nop",
        forms: &[
            Form {
                parameters: &[
                ],
                emits: &[
                    Emit { mnemonic: "nop", values: &[] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "not",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "not", position: 1, field: "alu_src_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "not", position: 2, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "not", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "not", position: 1, field: "alu_src_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "not", position: 2, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "not", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "or",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "or", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "or", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "or", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "or", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "or", position: 1, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "or", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "or", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "or", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "or", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "or", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "or", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "or", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "play",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "play", position: 1, field: "seq_wave_idx0_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "play", position: 2, field: "seq_wave_idx1_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "play", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "play", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "play", position: 1, field: "seq_wave_idx0_imm", min: 0, max: 1023, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "play", position: 2, field: "seq_wave_idx1_imm", min: 0, max: 1023, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "play", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "play", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "play_netzero",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "play_netzero", position: 1, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "play_netzero", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x90), Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "play_netzero", position: 1, field: "seq_fb_cmd_val_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "play_netzero", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Constant(0x90), Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "play_pulse",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "play_pulse", position: 1, field: "seq_fine_out_delay_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "play_pulse", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "play_pulse", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "play_pulse", position: 1, field: "seq_fine_out_delay_imm", min: 0, max: 2047, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "play_pulse", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "play_pulse", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "reset_netzero",
        forms: &[
            Form {
                parameters: &[
                ],
                emits: &[
                    Emit { mnemonic: "reset_netzero", values: &[] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "reset_ph",
        forms: &[
            Form {
                parameters: &[
                ],
                emits: &[
                    Emit { mnemonic: "reset_ph", values: &[] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_awg_gain",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_awg_gain", position: 1, field: "seq_gain0_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "set_awg_gain", position: 2, field: "seq_gain1_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_awg_gain", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_awg_gain", position: 1, field: "seq_gain0_imm", min: -32768, max: 32767, mask: 0xffff },
                    Parameter { kind: Kind::Immediate, owner: "set_awg_gain", position: 2, field: "seq_gain1_imm", min: -32768, max: 32767, mask: 0xffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_awg_gain", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_awg_offs",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_awg_offs", position: 1, field: "seq_offs0_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "set_awg_offs", position: 2, field: "seq_offs1_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_awg_offs", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_awg_offs", position: 1, field: "seq_offs0_imm", min: -32768, max: 32767, mask: 0xffff },
                    Parameter { kind: Kind::Immediate, owner: "set_awg_offs", position: 2, field: "seq_offs1_imm", min: -32768, max: 32767, mask: 0xffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_awg_offs", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_cond",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_cond", position: 1, field: "seq_cond_en_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "set_cond", position: 2, field: "seq_mask_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "set_cond", position: 3, field: "seq_op_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_cond", position: 4, field: "seq_else_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_cond", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_cond", position: 1, field: "seq_cond_en_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_cond", position: 2, field: "seq_mask_imm", min: 0, max: 32767, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_cond", position: 3, field: "seq_op_imm", min: 0, max: 7, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_cond", position: 4, field: "seq_else_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_cond", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2), Value::Argument(3)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_digital",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_digital", position: 1, field: "seq_out_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_digital", position: 2, field: "seq_out_mask_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "set_digital", position: 3, field: "seq_fine_out_delay_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_digital", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_digital", position: 1, field: "seq_out_val_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_digital", position: 2, field: "seq_out_mask_imm", min: 0, max: 255, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_digital", position: 3, field: "seq_fine_out_delay_imm", min: 0, max: 2047, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_digital", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_freq",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_freq", position: 1, field: "seq_nco_freq_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_freq", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_freq", position: 1, field: "seq_nco_freq_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_freq", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_latch_en",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_latch_en", position: 1, field: "seq_latch_en_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_latch_en", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_latch_en", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_latch_en", position: 1, field: "seq_latch_en_imm", min: 0, max: 1, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "set_latch_en", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_latch_en", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_mrk",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_mrk", position: 1, field: "seq_mrk_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_mrk", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_mrk", position: 1, field: "seq_mrk_imm", min: 0, max: 15, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_mrk", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_ph",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_ph", position: 1, field: "seq_nco_po_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_ph", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_ph", position: 1, field: "seq_nco_po_imm", min: 0, max: 1000000000, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_ph", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_ph_delta",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_ph_delta", position: 1, field: "seq_nco_delta_po_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_ph_delta", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_ph_delta", position: 1, field: "seq_nco_delta_po_imm", min: 0, max: 1000000000, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_ph_delta", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_scope_en",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "set_scope_en", position: 1, field: "seq_scope_en_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_scope_en", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "set_scope_en", position: 1, field: "seq_scope_en_imm", min: 0, max: 1, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "set_scope_en", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "set_time_ref",
        forms: &[
            Form {
                parameters: &[
                ],
                emits: &[
                    Emit { mnemonic: "set_time_ref", values: &[] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "stop",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "stop", position: 1, field: "stop_stat_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "stop", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "stop", position: 1, field: "stop_stat_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "stop", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                ],
                emits: &[
                    Emit { mnemonic: "stop", values: &[] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "sub",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "sub", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "sub", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "sub", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "sub", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "sub", position: 1, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "sub", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "sub", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "sub", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "sub", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "sub", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "sub", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "sub", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "sw_req",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "sw_req", position: 1, field: "srq_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "sw_req", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "sw_req", position: 1, field: "srq_imm", min: -2147483648, max: 2147483647, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "sw_req", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "test",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "test", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "test", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "test", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "test", position: 1, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "test", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "test", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "test", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "test", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "test", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "upd_param",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "upd_param", position: 1, field: "seq_cnt_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "upd_param", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "upd_param", position: 1, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "upd_param", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "upd_thres",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "upd_thres", position: 1, field: "seq_dio_thres_idx_imm", min: 0, max: 3, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "upd_thres", position: 2, field: "seq_fb_cmd_val_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "upd_thres", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Packed { base: 0x10, parts: &[(0, 0)] }, Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "upd_thres", position: 1, field: "seq_dio_thres_idx_imm", min: 0, max: 3, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "upd_thres", position: 2, field: "seq_fb_cmd_val_imm", min: 0, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "upd_thres", position: 3, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "fb_cmd", values: &[Value::Packed { base: 0x10, parts: &[(0, 0)] }, Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "wait",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "wait", position: 1, field: "seq_cnt_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "wait", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "wait", position: 1, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "wait", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "wait_sync",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "wait_sync", position: 1, field: "seq_cnt_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "wait_sync", values: &[Value::Argument(0)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "wait_sync", position: 1, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "wait_sync", values: &[Value::Argument(0)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "wait_trigger",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "wait_trigger", position: 1, field: "seq_trig_addr_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "wait_trigger", position: 2, field: "seq_cnt_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "wait_trigger", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "wait_trigger", position: 1, field: "seq_trig_addr_imm", min: 0, max: 15, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "wait_trigger", position: 2, field: "seq_cnt_imm", min: 0, max: 65535, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "wait_trigger", values: &[Value::Argument(0), Value::Argument(1)] },
                ],
            },
        ],
    },
    Definition {
        mnemonic: "xor",
        forms: &[
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "xor", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "xor", position: 2, field: "alu_rgt_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "xor", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "xor", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Immediate, owner: "xor", position: 1, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "xor", position: 2, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "xor", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "xor", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
            Form {
                parameters: &[
                    Parameter { kind: Kind::Register, owner: "xor", position: 1, field: "alu_lft_reg", min: 0, max: 63, mask: 0xffffffff },
                    Parameter { kind: Kind::Immediate, owner: "xor", position: 2, field: "alu_rgt_imm", min: -2147483648, max: 4294967295, mask: 0xffffffff },
                    Parameter { kind: Kind::Register, owner: "xor", position: 3, field: "alu_dst_l_reg", min: 0, max: 63, mask: 0xffffffff },
                ],
                emits: &[
                    Emit { mnemonic: "xor", values: &[Value::Argument(0), Value::Argument(1), Value::Argument(2)] },
                ],
            },
        ],
    },
];
