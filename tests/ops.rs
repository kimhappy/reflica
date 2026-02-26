use std::{
    hash::Hash,
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

struct Simple {
    value: i32,
}

#[reflica::reflica]
impl Deref for Simple {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

#[reflica::reflica]
impl DerefMut for Simple {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

struct Complex<'a, 'b, T, U> {
    value: T,
    marker: PhantomData<(&'a (), &'b U)>,
}

#[reflica::reflica]
impl<'a, T, U> Deref for Complex<'_, 'a, T, U>
where
    T: Eq,
    U: 'a + Hash,
{
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

#[reflica::reflica]
impl<'a, T, U> DerefMut for Complex<'_, 'a, T, U>
where
    T: Eq,
    U: 'a + Hash,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

#[test]
fn simple_test() {
    let mut value = Simple { value: 42 };

    let as_ref_i32: &i32 = value.as_ref();
    assert_eq!(*as_ref_i32, 42);

    let as_mut_i32: &mut i32 = value.as_mut();
    assert_eq!(*as_mut_i32, 42)
}

#[test]
fn complex_test() {
    let mut value = Complex::<_, ()> {
        value: "Hello, world!".to_string(),
        marker: PhantomData,
    };

    let as_ref_string: &String = value.as_ref();
    assert_eq!(*as_ref_string, "Hello, world!");

    let as_ref_str: &str = value.as_ref();
    assert_eq!(as_ref_str, "Hello, world!");

    let as_mut_string: &mut String = value.as_mut();
    assert_eq!(*as_mut_string, "Hello, world!");

    let as_mut_str: &mut str = value.as_mut();
    assert_eq!(as_mut_str, "Hello, world!")
}
