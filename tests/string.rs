struct Wrapper {
    value: String,
}

#[reflica::reflica]
impl Wrapper {
    type Target = String;

    pub fn new(value: String) -> Self {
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
fn string_test() {
    let mut value = Wrapper::new("Hello".into());

    let as_ref: &str = value.as_ref();
    assert_eq!(as_ref, "Hello");

    let as_mut: &mut String = value.as_mut();
    as_mut.push_str(", world!");
    assert_eq!(*as_mut, "Hello, world!")
}
