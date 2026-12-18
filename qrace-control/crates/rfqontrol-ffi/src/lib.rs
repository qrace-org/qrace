//! The C ABI of rfqontrol.
//!
//! Text and numbers cross the boundary; structures do not. Anything with structure is JSON.
//! Every function returns an [`RfqStatus`]; when it is not `RFQ_OK`,
//! [`rfq_last_error_message`] says why. No panic leaves the library.

mod error;
mod qblox;
mod text;

pub use error::{RfqStatus, rfq_last_error_message};
pub use qblox::*;
pub use text::rfq_free_string;
