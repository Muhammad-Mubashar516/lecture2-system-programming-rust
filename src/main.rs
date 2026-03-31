
fn get_heap_address() -> Box<i32> {
    let x = Box::new(50); 
    x                    
} 

fn main() {
    
    let ptr = get_heap_address();
    
    println!("Value from Heap: {}", ptr); 
    
}