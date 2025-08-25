//! A trait for converting a raw HTTP body into a specific type.

use bytes::Bytes;

/// A trait for converting a raw HTTP body into a specific type.
pub trait IntoRawBody: Sized {
    /// Converts a raw HTTP body into this type.
    fn from_raw_body(body: &[u8]) -> Self;
}

impl IntoRawBody for Vec<u8> {
    fn from_raw_body(body: &[u8]) -> Self {
        body.to_vec()
    }
}

impl IntoRawBody for Bytes {
    fn from_raw_body(body: &[u8]) -> Self {
        Bytes::copy_from_slice(body)
    }
}
