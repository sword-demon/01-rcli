fn main() {
    println!("Hello, rust!");

    let a_foo = Foo { bar: 1 };
    println!("{}", a_foo.bar());

    let another_foo = Foo { bar: 1 };
    println!("{:?}", another_foo.frobnicate());

    let fib: FunctionPointer = frobnicate;
    println!("Fib {}", fib(10));

    let mut mine: Box<i32> = Box::new(3);
    *mine = 5; // 解引用
    let mut now_its_mine = mine;
    *now_its_mine += 2;
    println!("Mine: {}", now_its_mine);
}

struct Foo<T> {
    bar: T,
}

impl<T> Foo<T> {
    fn bar(&self) -> &T {
        &self.bar
    }

    fn bar_mut(&mut self) -> &mut T {
        &mut self.bar
    }

    // Consumes self and returns the inner value
    // ownership of the value is moved out of the struct
    fn into_bar(self) -> T {
        self.bar
    }
}

trait Frobnicate<T> {
    fn frobnicate(self) -> Option<T>;
}

/// This code snippet is implementing a trait called `Frobnicate` for the `Foo<T>` struct.
impl<T> Frobnicate<T> for Foo<T> {
    fn frobnicate(self) -> Option<T> {
        Some(self.bar)
    }
}

fn frobnicate(n: u32) -> u32 {
    match n {
        0 => 1,
        1 => 1,
        _ => frobnicate(n - 1) + frobnicate(n - 2),
    }
}

/// 函数指针
type FunctionPointer = fn(u32) -> u32;
