use std::fmt;
use std::rc::Rc;

use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Figure;
use crate::wire;

/// A part of a drawing, already written as it travels: what has not changed is neither drawn nor read again.
#[doc(hidden)]
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Layer(Rc<Vec<u8>>);

impl Layer {
    pub(super) fn of(figures: &[Figure]) -> Self {
        Self(Rc::new(wire::encode(figures)))
    }

    pub fn weight(&self) -> usize {
        self.0.len()
    }

    pub fn figures(&self) -> Vec<Figure> {
        wire::decode(&self.0).unwrap_or_default()
    }
}

impl fmt::Debug for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.figures().fmt(f)
    }
}

impl Serialize for Layer {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(&self.0)
    }
}

struct Written;

impl Visitor<'_> for Written {
    type Value = Layer;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a part of a drawing")
    }

    fn visit_bytes<E: Error>(self, bytes: &[u8]) -> Result<Layer, E> {
        Ok(Layer(Rc::new(bytes.to_vec())))
    }

    fn visit_byte_buf<E: Error>(self, bytes: Vec<u8>) -> Result<Layer, E> {
        Ok(Layer(Rc::new(bytes)))
    }
}

impl<'de> Deserialize<'de> for Layer {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_byte_buf(Written)
    }
}
