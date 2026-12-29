src/bastion/crates/core/src/types.rs
use std::collections::{BTreeMap, HashMap};
use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};

/// Represents a generic integer type with infinite precision support via BigInt.
pub struct AnyInteger<T> {
    value: T,
}

impl Default for AnyInteger<u32> {
    fn default() -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = u32::MAX.wrapping_sub(4); // Ensure we have enough bits for the max value of any integer (unsigned)
        AnyInteger { value: T::from_be_bytes(result, 16).into() }
    }
}

impl<T> Default for AnyInteger<T> where T: std::fmt::Display + Clone {
    fn default() -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = u32::MAX.wrapping_sub(4); // Ensure we have enough bits for the max value of any integer (unsigned)
        AnyInteger { value: T::from_be_bytes(result, 16).into() }
    }
}

impl<T> From<u32> for AnyInteger<T> where T: std::fmt::Display + Clone {
    fn from(value: u32) -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = value.wrapping_sub(4); 
        AnyInteger { value }
    }
}

impl<T> From<&T> for AnyInteger<T> where T: std::fmt::Display + Clone {
    fn from(value: &T) -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = value.wrapping_sub(4); 
        AnyInteger { value }
    }
}

impl<T> From<&T> for &AnyInteger<T> where T: std::fmt::Display + Clone {
    fn from(value: &T) -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = value.wrapping_sub(4); 
        AnyInteger { value }
    }
}

impl<T> From<&T> for &AnyInteger<u32> where T: std::fmt::Display + Clone {
    fn from(value: &u32) -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = value.wrapping_sub(4); 
        AnyInteger::from(*value)
    }
}

impl<T> From<&T> for &AnyInteger<u64> where T: std::fmt::Display + Clone {
    fn from(value: &u64) -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = value.wrapping_sub(4); 
        AnyInteger::from(*value)
    }
}

impl<T> From<&T> for &AnyInteger<u32> where T: std::fmt::Display + Clone {
    fn from(value: &u32) -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = value.wrapping_sub(4); 
        AnyInteger::from(*value)
    }
}

impl<T> From<&T> for &AnyInteger<u64> where T: std::fmt::Display + Clone {
    fn from(value: &u64) -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type if needed
        result[0] = value.wrapping_sub(4); 
        AnyInteger::from(*value)
    }
}

impl<T> From<&T> for &AnyInteger<u32> where T: std::fmt::Display + Clone {
    fn from(value: &u32) -> Self {
        let mut result = [0u8; 1]; // Minimal padding to make it work as a single element type
