fn main() {
	println!("Hello, world!");
}

#[test]
fn learning_slice() {
	/* 
		A. Slice
	     Slice is a reference to some portion of a data collection. Data collection is 
			 a data structure that can hold multiple values like array.
			 With Slice, we can get a portion of data from array, 
			 for example we have an array of numbers [1, 2, 3, 4, 5], we can
			 use Slice to get a portion of data from that array, for example [1, 2, 3].

			 noted :
			 1. To use slice, we have to use range.
			 2. Slice is reference, so it doesn't own the data, it only borrows the data from the data collection.
	*/
	let x: [i32; 5] = [1, 2, 3, 4, 5];

	// 1. Slice with Full range (RangeFull)
	let full_range_slice: &[i32] = &x[..];
	println!("Full range slice : {:?}", full_range_slice); // output : [1, 2, 3, 4, 5]

	// 2. Slice with Exclusive Range (Range)
	let exclusive_range_slice: &[i32] = &x[1..3]; // output : [2, 3]
	println!("Exclusive range slice : {:?}", exclusive_range_slice);

	// 3. Slice with Inclusive Range (RangeInclusive)
	let inclusive_range_slice: &[i32] = &x[1..=3]; // output : [2, 3, 4]
	println!("Inclusive range slice : {:?}", inclusive_range_slice);

	// 4. Slice with RangeFrom (RangeFrom)
	let range_from_slice: &[i32] = &x[2..];
	println!("Range From slice : {:?}", range_from_slice); // output : [3, 4, 5]

	// 5.Slice with RangeTo (RangeTo)
	let range_to_slice: &[i32] = &x[..3];
	println!("Range To slice : {:?}", range_to_slice); // output : [1, 2, 3]

	// 6.Slice with RangeToInclusive (RangeToInclusive)
	let range_to_inclusive_slice: &[i32] = &x[..=3];
	println!("Range To Inclusive slice : {:?}", range_to_inclusive_slice); // output : [1, 2, 3, 4]
}