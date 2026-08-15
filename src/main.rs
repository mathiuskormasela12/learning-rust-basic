fn main() {
    println!("Hello, world!");
}

#[test]
fn for_loop() {
    let rain_tree_members_that_i_love: [&str; 3] = ["Ayase Kotori", "Sato Rika", "Endo Rino"];

    // For Loop in Rust is used to iterate array
    for member in rain_tree_members_that_i_love {
        println!("I love {}!", member);
    }
}

#[test]
fn range_data_type() {
    // Range formula is start..end

    // Inclusive Range, Range that include all items from start to end
    let inclusive_range = 0..=5; // Range from 0 to 5 
    println!("Inclusive Range: {:?}", inclusive_range);
    println!("{}", inclusive_range.start()); // to get the start of the range
    println!("{}", inclusive_range.end()); // to get the end of the range

    // Exclusive Range, Rang that include all items from start to end but not include the end
    let exclusive_range = 0..5;  // Range from 0 to 4, so the last item is 4 not 5 even though if we print this range we will see 0..5, this one is called as Exclusive Range
    println!("Exclusive Range: {:?}", exclusive_range);
}

#[test]
fn loop_with_range() {
    let rain_tree_members_that_i_love: [&str; 3] = ["Ayase Kotori", "Sato Rika", "Endo Rino"];

    // Loop with range is used to iterate array with index
    for index in 0..3 {
        println!("I love {}!", rain_tree_members_that_i_love[index]);
    }
}