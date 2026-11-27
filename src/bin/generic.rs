struct GenericStruct<T, F> {
    name: T,
    age: F,
}
impl<T, F> GenericStruct<T, F> {
    fn new(&self) -> &T {
        &self.name
    }
}

enum Option<T> {
    Some(T),
    None,
}

fn main() {
    let number_list = vec![34, 50, 25, 100, 65];

    let result = generic_largest(&number_list);
    println!("The largest number is {result}");

    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = generic_largest(&char_list);
    println!("The largest char is {result}");

    let mut unknown_struct = GenericStruct {
        name: String::from("Dhiraj"),
        age: 32,
    };
}

fn generic_largest<T>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}
