struct Wrapper {
    value: i32,
}

#[reflica::reflica]
impl Wrapper {
    type Target = i32;

    pub fn new(value: i32) -> Self {
        Self { value }
    }

    fn deref(&self) -> &Self::Target {
        &self.value
    }

    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

#[test]
fn i32_test() {
    let mut value = Wrapper::new(42);

    let as_ref_i32: &i32 = value.as_ref();
    assert_eq!(*as_ref_i32, 42);

    let as_mut_i32: &mut i32 = value.as_mut();
    assert_eq!(*as_mut_i32, 42)
}
