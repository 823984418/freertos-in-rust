/*
 * FreeRTOS Kernel <DEVELOPMENT BRANCH>
 * Copyright (C) 2021 Amazon.com, Inc. or its affiliates. All Rights Reserved.
 *
 * SPDX-License-Identifier: MIT
 *
 * [AMENDMENT] This module is the Rust equivalent of FreeRTOSConfig.h.
 * Configuration is done via:
 * - Cargo features for major toggles
 * - Constants in this module for numeric values
 * - `user-config` feature for user-provided hardware-specific values
 */

//! FreeRTOS Configuration
//!
//! This module provides the Rust equivalent of `FreeRTOSConfig.h`.
//!
//! # Hardware-Specific Configuration
//!
//! **WARNING**: By default, this crate uses a placeholder CPU clock frequency
//! (80MHz) which is almost certainly WRONG for your hardware! SysTick timing
//! will be incorrect without proper configuration.
//!
//! To provide the correct CPU clock for your hardware, enable the `user-config`
//! feature and define the required symbol in your crate:
//!
//! ```ignore
//! // In your main.rs or lib.rs:
//! #[no_mangle]
//! pub static FREERTOS_CONFIG_CPU_CLOCK_HZ: u32 = 32_000_000;  // Your CPU clock
//!
//! // For RISC-V, also provide the MTIME frequency:
//! #[no_mangle]
//! pub static FREERTOS_CONFIG_MTIME_HZ: u32 = 10_000_000;  // Your timer frequency
//! ```
//!
//! The tick rate (`configTICK_RATE_HZ`) is fixed at 1000Hz (1ms ticks), which is
//! standard for most FreeRTOS applications.

#[allow(unused_imports)]
use crate::types::*;

#[cfg(feature = "user-config")]
include!(concat!(env!("BUILD_DIR"), "/freertos_in_rust_config.rs"));

#[cfg(not(feature = "user-config"))]
include!("../freertos_in_rust_config.rs");
