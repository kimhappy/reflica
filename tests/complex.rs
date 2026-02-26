use std::{hash::Hash, marker::PhantomData};

struct Wrapper<'a, 'b, T, U> {
    value: T,
    marker: PhantomData<(&'a (), &'b U)>,
}

trait MyTrait<V, W> {
    fn my_fn(&self) -> (V, W);
}

#[reflica::reflica]
impl<'a, T, U> MyTrait<i32, i32> for Wrapper<'_, 'a, T, U>
where
    T: Eq,
    U: 'a + Hash,
{
    fn my_fn(&self) -> (i32, i32) {
        (43, 44)
    }

    fn deref(&self) -> &T {
        &self.value
    }

    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

#[test]
fn complex_test() {
    let mut value = Wrapper::<_, ()> {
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
    assert_eq!(as_mut_str, "Hello, world!");

    let vw: (i32, i32) = value.my_fn();
    assert_eq!(vw, (43, 44))
}
