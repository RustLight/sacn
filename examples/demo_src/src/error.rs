// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright 2020 sacn Developers
//
// Licensed under the Apache License, Version 2.0, <LICENSE-APACHE or
// http://apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
// http://opensource.org/licenses/MIT>, at your option. This file may not be
// copied, modified, or distributed except according to those terms.
//
// This file was created as part of a University of St Andrews Computer Science BSC Senior Honours Dissertation Project.

/// `DemoError` wraps the sACN and standard library errors the demo can hit, so they can all be returned with `?`.
///
/// sACN crate errors are wrapped in `Sacn(::sacn::error::errors::SacnError)`.
///
/// Std io errors are wrapped in `Io(::std::io::Error)`.
///
/// Boolean parse errors from Std str `ParseBoolError` are wrapped in `BoolStr(::std::str::ParseBoolError)`.
pub mod errors {
    use thiserror::Error;

    #[derive(Error, Debug)]
    pub enum DemoError {
        #[error(transparent)]
        Sacn(#[from] ::sacn::error::errors::SacnError),

        #[error(transparent)]
        Io(#[from] ::std::io::Error),

        #[error(transparent)]
        BoolStr(#[from] ::std::str::ParseBoolError),
    }

    pub type Result<T> = std::result::Result<T, DemoError>;
}
