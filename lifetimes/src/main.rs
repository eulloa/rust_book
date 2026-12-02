// The main aim of lifetimes is to prevent dangling references, which, if they were allowed to
// exist, would cause a program to reference data other than the data it's intended to reference
//
use std::cmp::Ordering;

fn does_not_compile() {
    // let r;
    //
    // {
    //     let x = 5;
    //     r = &x;
    // }
    //
    // println!("r: {}", r);
}

/*fn compare_string_slices(a: &str, b: &str) {
    let a_length = a.len();
    let b_length = b.len();

    match a_length.cmp(&b_length) {
        Ordering::Less => {
            println!("The longest string is {}", b)
        },
        Ordering::Greater => {
            println!("The longest string is {}", a)
        },
        Ordering::Equal => {
            println!("Same length!")
        }
    }   
}*/

// The function signature now tells Rust that for some lifetime 'a, the function takes two parameters, both of which are string slices that live at least as long as lifetime 'a. The function signature also tells Rust that the string slice returned from the function will live at least as long as lifetime 'a. In practice, it means that the lifetime of the reference returned by the longest function is the same as the smaller of the lifetimes of the values referred to by the function arguments. These relationships are what we want Rust to use when analyzing this code.

// Remember, when we specify the lifetime parameters in this function signature, we’re not changing the lifetimes of any values passed in or returned. Rather, we’re specifying that the borrow checker should reject any values that don’t adhere to these constraints. Note that the longest function doesn’t need to know exactly how long x and y will live, only that some scope can be substituted for 'a that will satisfy this signature.

// Ultimately, lifetime syntax is about connecting the lifetimes of various parameters and return
// values of functions. Once they're connected, Rust has enough information to allow memory-safe
// operations and disallow operations that would create dangling references or otherwise violate
// memory safety

fn compare_string_slices<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let longest = compare_string_slices("hello!", "boomer!!!");
    println!("the longest is {longest}");
}
