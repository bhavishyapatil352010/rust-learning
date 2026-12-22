const BASH:u8=143; //ya can make global variable by using const.
fn main() {
    
    println!("=========================================");
     println!("            simple datatypes            ");
    println!("=========================================");
    
    // trying rusting rust by my rusty skills
    
    println!("\nits GLOBAL CONSTANT 'BASh' = {BASH}"); // and can use it anywere
    
    let v:isize=45; // usize refers to get size of bites costom
    println!("\npositive int. ={}",v);// we can also use ("{v}");
    
    let sentence:&str="hello world";//&str refers to unmutable string
    println!("\n{}",sentence);
    // you can mut. larp by adding mut infront.
    let larp=String::from("\n its variable of mutable string 'larp'=\nI am the greatest human.");
    println!("{larp}");
    
    let mut mutableshit:isize= 34; // mut is the fn to make mutable int. 
    println!("\nits a mutable var. 'mutableshit'={}",mutableshit);
    
    mutableshit=123;//like this 
    println!("\nit's mutableshit too but after mutation={}",mutableshit);
    
    let addition:isize=v+mutableshit;//we can add int variables 
    println!("\nits addition of v & mutableshit {addition}");
    let subtraction= v-mutableshit;
    println!("and its subtractin of {subtraction}");
     println!("=========================================");
    let _m = dressupdarling(17,17);
    
}
/* ya can make another function by using fn 
 * but make sure having main() fn too and thats
 * main fn of all. */
 //ya can use multiple line coment with starting with /* and end with */
fn dressupdarling(age:usize,age2:usize) {
    //tuple 
    let gojo:(&str,usize)=("gojo",age); //ya can make tuple like  this 
     println!("\nName {}",gojo.0 );
    println!("Age {}",gojo.1 );
    
    //destructuring
    let marine:(&str,usize)=("marine",age2);
    let (name_,age_)=marine; // this is other type to put it 
    println!("Name {name_}\nAge{age_}");
}
