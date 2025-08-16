fn main() {
	println!("Hello 世界!");
}

/* 
	A. Rust's Memory Management
	   Before talking about Rust's Memory Management,
		 let's we talk about this term in general.
		 Usually when we talk about memory management,
		 we talk about how to prevent our app to crash 
		 because of our memory is full. This one can be done
		 by removing unused variable or data in our app.

		 In general, this memory management can be done
		 automatically by our programming language (like Java,
		 Go or Node Js) using feature called garbage collector or
		 this one can be done manually like in C/C++.

		 Garbage Collector will only run after reaching
		 spesific max heap limit, so the unused data will not be 
		 removed always, instead Garbage collector will wait
		 until our app reach certain treshold of heap/memory limit.

		 Rust basically has different view for doing this
		 memory management. Rust doesn't have Garbage Collector
		 and also we can't done this memory management  manually.
		 Instead, Rust will always remove our unsed variable or data
		 real-time after the code is execute and the data/variable 
		 becomes unused variable or data.

		 Rust has two sepraate items in their memory, first item called
		 as stack and the second item called heap. Let's us talk about 
		 these items :

		 1. Stack
		    Stack basically is a place where our data
				is stored as stack data-stucture (tumpukan in bahasa), last in first out.
				And all data that is stored in stack should be a fixed-size data. List of executed
				code in stack is called as Stack Frame. The Stack Frame will be removed after the 
				code has been finished to be executed and this one will be done to the last
				stack frame that was executed. I mean when the A-B-C is executed, the C will
				be removed first and A is last.
		 2. Heap
		 	  Heap basically is a place to store data as well but unlike stack, 
				we will request to heap and then Memory Allocator will find an empty
				area in heap and store our data on that area and we will be given
				a pointer to know location where our data is stored in heap and the pointer
				wil has fixed-size as well and will be saved in the stack.
*/

#[test]
fn string_data_type() {
	/* 
		B. String Slice and String
	     Rust has two text data-type, String slice and String. 
			 
			 1. String Slice 
			 	  String slice is a fixed-size data type and the value
					will be stored on Stack. Fixed-size means, we can't update
					the value in memory even though the variable is mutate variable.
					When we change its value, basically Rust will create a new value
					and still keep the old value in memory. 

					Formula :
					let variable_name: &str = "Value";
			 2. String
			 	  In the other hand, String isn't fixed-size data type and we
					can update its value as long as the variable is mutate variable
					and the value will be stored in Heap instead. 

					Formula :
					let variable_name = String::from("Value");

			 Noted :
			 - String and String Slice have a lot of method, 
			 	 but we have to check in Rust Docs if that method will update the current value
				 or will create a new value instead.
	*/

	// String slice
	let mut name: &str = " Matthew Kormasela ";
	println!("私は{}です。", name);
	name = " Test "; // even looks like we've changed its value and we can see the changes with println! macro, basically Rust just create a new value for this update, so the old value is still in memory
	println!("私は{}です。", name);
	println!("{}", name.len()); // Method for checking string length
	let trim = name.trim(); // to trim white-space on front and back of string, this one will create a new value instead. So We'll define a new variable to put the trimed text and trhe name variable still will be the same
	println!("私は{}です。", trim);

	// String
	let mut x: String = String::from("Hinase");
	println!("{}", x);
	x.push_str("-chan"); // to adding string (not creating new value)
	println!("{}", x);
	let latest_x = x.replace("-chan", "-san"); // to replace string, to replace -chan to -san. (will create a new value, so we create a new variable to store it)
	println!("{}", latest_x);
	let nawa: String = String::from(" Rust "); 
	println!("nawa length = {}", nawa.len()); // Method for checking string length
}