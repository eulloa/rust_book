use std::fmt::Display;

fn main() {
    let post = SocialPost {
        username: String::from("eulloa"),
        content: String::from("fun with Rust traits"),
        reply: false,
        repost: false,
    };

    println!("1 new post: {}", post.summary());

    let second_post = SocialPost {
        username: String::from("eulloa345"),
        content: String::from("fun with Rust traits 345"),
        reply: false,
        repost: false,
    };

    println!("another new post: {}", second_post.default_summary());

    notify(&post);
}

// Traits
pub trait Summary {
    fn summary(&self) -> String;
}

pub trait SummaryWithDefaultImplementation {
    fn default_summary(&self) -> String {
        String::from("(Read more...)")
    }
}

// structs
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String
}

pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool
}

impl Summary for NewsArticle {
    fn summary(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

impl Summary for SocialPost {
    fn summary(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

impl SummaryWithDefaultImplementation for SocialPost {}

// Using traits as parameters
pub fn notify_with_trait_param(item: &impl Summary) {
    println!("Breaking news! - {}", item.summary());
}

// Trait bound syntax
pub fn notify<T: Summary>(item: &T) {
    println!("Breaking news! - {}", item.summary());
}

// Trait syntax is convenient and makes for more concise code in simple cases, while the fuller trait bound syntax can express more complexity in other cases. For example, we can have two parameters that implement Summary. This is useful if you want both params to be of different types (but each implement Summary). Doing so with the impl Trait syntax looks like this:
pub fn notify_impl_trait_syntax(item1: &impl Summary, item2: &impl Summary) {}

// Using the Trait bound syntax allows you to have both params confined to the same type
pub fn notify_trait_bound_syntax<T: Summary>(item1: &T, item2: &T) {}

// Multiple trait bounds with the + Syntax (assume Display is a trait)
// pub fn notify(item: &(Summary + Display)) {}
// or alternatively
// pub fn notify<T: Summary + Display>(item: &T) {}
//

// Clearer Trait Bounds with where Clauses
// pub fn some_function(T: Display + Clone, U: Clone + Debug)(t: &T, u: &T) -> i32 {}

// instead you can write
// pub fn some_function<T, U>(t: &T, u: &U) -> i32 where T: Diplay + Clone, U: Clone + Debug
//
// Returning Types that implement traits
fn returns_summarizable() -> impl Summary {
    SocialPost {
        username: String::from("My cool username"),
        content: String::from("This is the content"),
        reply: false,
        repost: false
    }
}

// Using trait bounds to conditionally implement methods
/*By using a trait bound with an impl block that uses generic type parameters, we can implement methods conditionally for types that implement the specified traits. For example, the type Pair<T> always implements the new function to return a new instance of Pair<T> (recall from the “Method Syntax” section of Chapter 5 that Self is a type alias for the type of the impl block, which in this case is Pair<T>). But in the next impl block, Pair<T> only implements the cmp_display method if its inner type T implements the PartialOrd trait that enables comparison and the Display trait that enables printing.
*/ 
struct Pair<T> {
    x: T,
    y: T
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self {x, y}
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

/* We can also conditionally implement a trait for any type that implements another trait. Implementations of a trait on any type that satisfies the trait bounds are called blanket implementations and are used extensively in the Rust standard library. For example, the standard library implements the ToString trait on any type that implements the Display trait. The impl block in the standard library looks similar to this code: 

impl<T: Display> ToString for T {
    // snpip 
}
*/

