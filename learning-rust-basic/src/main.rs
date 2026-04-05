fn main() {
    println!("Hello, world!");
}

#[test]
fn learning_reference_and_borrowing() {
	let first_name = String::from("Yuuka");
	let last_name = String::from("Suzuki");

	/*
		Below is called as reference in Rust.
		Reference is way to create a reference to the owner of data
		and if the reference is removed from memory, the data will not be
		removed from memory because the data is still owned by the owner and
		we only borrow the data from the owner.
		
		Formula :
		&data_type => when defining the refeference variable
		&variable_name => when using the reference variable
	*/
	let full_name = get_full_name(&first_name, &last_name); // don't forget to add the & symbol to the variables when passing the reference to the function
	println!("{}", full_name);
	println!("first_name: {}", first_name);
	println!("last_name: {}", last_name);
}

// adding reference to the function parameters
fn get_full_name(first_name: &String, last_name: &String) -> String {
  format!("{} {}", first_name, last_name)
}

#[test]
fn learning_reference_and_borrowing_with_mutable_data() {
	let first_name = String::from("Yuuka");
	let mut last_name = String::from("Suzuki");

	// to make the reference mutable, we need to add the &mut symbol to the reference variable
	let full_name = get_full_name_with_mutable_data(&first_name, &mut last_name);
	println!("{}", full_name);
	println!("first_name: {}", first_name);
	println!("last_name: {}", last_name);

	/*
		Noted:
		Rust does not allow to have multiple mutable reference to the same owner.
		But it allows to have multiple immutable reference to the same owner.

		Dangling Pointer : when a reference is pointing to a data that is no longer in memory.
		To solve this, we have to prevent to return reference as return value from the function
		but just return the value when it generated from the function
	*/
}

fn get_full_name_with_mutable_data(first_name: &String, last_name: &mut String) -> String {
	last_name.push_str(" Kormasela");
	format!("{} {}", first_name, last_name)
}