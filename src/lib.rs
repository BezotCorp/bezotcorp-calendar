//! Gregorian calendar utilities for leap years, month lengths, and date parsing.
//!
//! # Example
//!
//! ```
//! use bezotcorp_calendar::Calendar;
//!
//! assert!(Calendar::is_leap_year(2024));
//! assert_eq!(Calendar::days_in_month(2024, 2), Some(29));
//!
//! assert!(Calendar::parse_date("2024-02-29").is_some());
//! assert!(Calendar::parse_date("2023-02-29").is_none());
//! ```

pub mod calendar;

pub use calendar::Calendar;
