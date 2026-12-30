use std::fmt;

use serde::Serialize;
use serde::ser::{
    self, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple, SerializeTupleStruct, SerializeTupleVariant,
};

const MORE: u8 = 0x80;

/// Writes the same bytes as `postcard`, whose layers cost a plugin half of its time when they are interpreted.
#[derive(Debug, Default)]
pub(super) struct Writer {
    out: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Unwritable;

impl fmt::Display for Unwritable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a list without a length cannot be written")
    }
}

impl std::error::Error for Unwritable {}

impl ser::Error for Unwritable {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self
    }
}

type Done = Result<(), Unwritable>;

impl Writer {
    pub(super) fn with_room(bytes: usize) -> Self {
        Self { out: Vec::with_capacity(bytes) }
    }

    pub(super) fn written(self) -> Vec<u8> {
        self.out
    }

    #[inline]
    fn number(&mut self, mut number: u64) {
        while number >= u64::from(MORE) {
            self.out.push(number as u8 | MORE);
            number >>= 7;
        }
        self.out.push(number as u8);
    }

    #[inline]
    fn small(&mut self, mut number: u32) {
        while number >= u32::from(MORE) {
            self.out.push(number as u8 | MORE);
            number >>= 7;
        }
        self.out.push(number as u8);
    }

    fn bytes(&mut self, bytes: &[u8]) {
        self.small(bytes.len() as u32);
        self.out.extend_from_slice(bytes);
    }
}

impl<'w> ser::Serializer for &'w mut Writer {
    type Ok = ();
    type Error = Unwritable;
    type SerializeSeq = &'w mut Writer;
    type SerializeTuple = &'w mut Writer;
    type SerializeTupleStruct = &'w mut Writer;
    type SerializeTupleVariant = &'w mut Writer;
    type SerializeMap = &'w mut Writer;
    type SerializeStruct = &'w mut Writer;
    type SerializeStructVariant = &'w mut Writer;

    fn is_human_readable(&self) -> bool {
        false
    }

    fn serialize_bool(self, value: bool) -> Done {
        self.serialize_u8(value.into())
    }

    fn serialize_i8(self, value: i8) -> Done {
        self.serialize_u8(value.cast_unsigned())
    }

    fn serialize_i16(self, value: i16) -> Done {
        self.serialize_i32(value.into())
    }

    fn serialize_i32(self, value: i32) -> Done {
        self.small(((value << 1) ^ (value >> 31)).cast_unsigned());
        Ok(())
    }

    fn serialize_i64(self, value: i64) -> Done {
        self.number(((value << 1) ^ (value >> 63)).cast_unsigned());
        Ok(())
    }

    fn serialize_u8(self, value: u8) -> Done {
        self.out.push(value);
        Ok(())
    }

    fn serialize_u16(self, value: u16) -> Done {
        self.small(value.into());
        Ok(())
    }

    fn serialize_u32(self, value: u32) -> Done {
        self.small(value);
        Ok(())
    }

    fn serialize_u64(self, value: u64) -> Done {
        self.number(value);
        Ok(())
    }

    fn serialize_f32(self, value: f32) -> Done {
        self.out.extend_from_slice(&value.to_le_bytes());
        Ok(())
    }

    fn serialize_f64(self, value: f64) -> Done {
        self.out.extend_from_slice(&value.to_le_bytes());
        Ok(())
    }

    fn serialize_char(self, value: char) -> Done {
        self.serialize_str(value.encode_utf8(&mut [0; 4]))
    }

    fn serialize_str(self, value: &str) -> Done {
        self.bytes(value.as_bytes());
        Ok(())
    }

    fn serialize_bytes(self, value: &[u8]) -> Done {
        self.bytes(value);
        Ok(())
    }

    fn serialize_none(self) -> Done {
        self.serialize_u8(0)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Done {
        self.out.push(1);
        value.serialize(self)
    }

    fn serialize_unit(self) -> Done {
        Ok(())
    }

    fn serialize_unit_struct(self, _: &'static str) -> Done {
        Ok(())
    }

    fn serialize_unit_variant(self, _: &'static str, index: u32, _: &'static str) -> Done {
        self.serialize_u32(index)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, value: &T) -> Done {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, _: &'static str, index: u32, _: &'static str, value: &T) -> Done {
        self.small(index);
        value.serialize(self)
    }

    fn serialize_seq(self, length: Option<usize>) -> Result<Self, Unwritable> {
        self.small(length.ok_or(Unwritable)? as u32);
        Ok(self)
    }

    fn serialize_tuple(self, _: usize) -> Result<Self, Unwritable> {
        Ok(self)
    }

    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Unwritable> {
        Ok(self)
    }

    fn serialize_tuple_variant(self, _: &'static str, index: u32, _: &'static str, _: usize) -> Result<Self, Unwritable> {
        self.small(index);
        Ok(self)
    }

    fn serialize_map(self, length: Option<usize>) -> Result<Self, Unwritable> {
        self.serialize_seq(length)
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Unwritable> {
        Ok(self)
    }

    fn serialize_struct_variant(self, _: &'static str, index: u32, _: &'static str, _: usize) -> Result<Self, Unwritable> {
        self.small(index);
        Ok(self)
    }
}

macro_rules! holds {
    ($($what:ident :: $add:ident),*) => {
        $(impl $what for &mut Writer {
            type Ok = ();
            type Error = Unwritable;

            fn $add<T: Serialize + ?Sized>(&mut self, value: &T) -> Done {
                value.serialize(&mut **self)
            }

            fn end(self) -> Done {
                Ok(())
            }
        })*
    };
}

macro_rules! has_fields {
    ($($what:ident),*) => {
        $(impl $what for &mut Writer {
            type Ok = ();
            type Error = Unwritable;

            fn serialize_field<T: Serialize + ?Sized>(&mut self, _: &'static str, value: &T) -> Done {
                value.serialize(&mut **self)
            }

            fn end(self) -> Done {
                Ok(())
            }
        })*
    };
}

holds!(
    SerializeSeq::serialize_element,
    SerializeTuple::serialize_element,
    SerializeTupleStruct::serialize_field,
    SerializeTupleVariant::serialize_field
);
has_fields!(SerializeStruct, SerializeStructVariant);

impl SerializeMap for &mut Writer {
    type Ok = ();
    type Error = Unwritable;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Done {
        key.serialize(&mut **self)
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Done {
        value.serialize(&mut **self)
    }

    fn end(self) -> Done {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[derive(Serialize)]
    enum Thing {
        Nothing,
        One(String),
        Pair(i64, f32),
        Whole { is_on: bool, name: Option<char>, sizes: Vec<u16> },
    }

    #[derive(Serialize)]
    struct Alone(u64);

    #[derive(Serialize)]
    struct Empty;

    fn is_the_same(value: &(impl Serialize + ?Sized)) {
        let mut writer = Writer::default();
        value.serialize(&mut writer).expect("it can be written");
        assert_eq!(writer.out, postcard::to_allocvec(value).expect("it can be written"));
    }

    #[test]
    fn it_writes_what_postcard_writes() {
        let numbers = [0, 1, 63, 64, 127, 128, 16_383, 16_384, i64::from(i32::MAX), i64::from(i32::MIN), i64::MAX, i64::MIN];
        for number in numbers {
            is_the_same(&(number, -number.saturating_abs(), number as i32, number as i16, number as i8));
            is_the_same(&(number as u64, number as u32, number as u16, number as u8, Alone(number as u64), number as f64));
        }
        is_the_same(&[Thing::Nothing, Thing::One("ñandú".into()), Thing::Pair(-5, 0.25)]);
        is_the_same(&Thing::Whole { is_on: true, name: Some('é'), sizes: (0..300).collect() });
        is_the_same(&Thing::Whole { is_on: false, name: None, sizes: Vec::new() });
        is_the_same(&(BTreeMap::from([("a", 1_u8), ("b", 2)]), (), Empty, serde_bytes::Bytes::new(&[7; 200]), "a".repeat(20_000)));
    }
}
