fn main() {
    let mut mine: Box<i32> = Box::new(3);
    *mine = 5; // 解引用
    let mut now_its_mine = mine;
    *now_its_mine += 2;
    println!("Mine: {}", now_its_mine);
}

#[cfg(test)]
mod tests {
    #[test]
    fn adds_numbers() {
        let mut value = Box::new(3);
        *value = 5;
        *value += 2;
        assert_eq!(*value, 7);
    }
}
