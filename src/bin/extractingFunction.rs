fn main() {
    let vec: Vec<i32> = vec![2, 62, 5, 7, 12, 7];
    let mut largest = &vec[0];

    for item in &vec {
        if item > largest {
            largest = item;
        }
    }
    println!("the largest is {}", largest);
    let result = find_largest(&vec);
    println!("the largest is {}", result);
}

fn find_largest(arr: &[i32]) -> &i32 {
    let mut largest = &arr[0];

    for items in arr {
        if items > largest {
            largest = items
        }
    }
    largest
}
