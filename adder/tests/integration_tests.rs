use adder::add;

mod common;

#[test]
fn it_adds() {
    common::setup();

    let result = add(1, 1);
    assert_eq!(result, 2);
}
