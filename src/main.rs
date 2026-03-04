
fn main() {

    shuntyard("10+2*8(4/2)".to_string());
    println!("success");
}




fn shuntyard(postfix : String)  {


    let mut stack : Vec<String> = Vec::new();
    let mut output : Vec<String> = Vec::new();

    let mut num_cache : String = String::new();
    
    for c in postfix.trim().chars() {
        
        let c = c.to_string();

        if  c.parse::<u8>().is_ok() {

            num_cache += &c.clone();

        } else if ["+", "-", "*", "/" ,"(", ")"].contains(&c.as_str()) {

            if num_cache != "" {
                output.push(num_cache.clone());
                num_cache.clear();
            }


            if stack.len() > 0 {
                let mut cache = stack.pop().unwrap();

                println!("stack size is bigger than zero");


                if c == "+" || c == "-" {


                    println!("c is + or - = {c}");

                    match cache.as_str() {

                        "+" | "-" => {
                            output.push(cache);
                            stack.push(c);
                        },

                        "*" | "/" => {
                            output.push(cache);
                            stack.push(c);
                        },

                        "(" => {
                            stack.push(cache);
                            stack.push(c);
                        },

                        _ => panic!()
                    }

                } else if c == "*" || c == "/" {

                    println!("c is * or / = {c}");

                    match cache.as_str() {

                        "+" | "-" => {
                            stack.push(cache);
                            stack.push(c);
                        },

                        "*" | "/" => {
                            output.push(cache);
                            stack.push(c);
                        },

                        "(" | ")" => {
                            stack.push(cache);
                            stack.push(c);
                        },

                        _ => panic!()
                    }


                } else if c == "(" {

                    println!("c is ( = {c}");

                    stack.push(cache);
                    stack.push(c);

                    

                } else if c == ")" {

                    println!("c is ) = {c}");
                    println!("{cache}");
                    if cache != "(" {

                        output.push(cache);

                        for x in 0..stack.len() {

                            let cache2 = stack.pop().unwrap();

                            if cache2 != "(" {

                                output.push(cache2);

                            }
                        
                        
                        }
                    }


                }

            } else {

                println!("c = {c}");
                stack.push(c);

            }
            

        }


    } 

    
    if num_cache != "" {
        output.push(num_cache.clone());
        num_cache.clear();
    }

    println!("{:?}", stack);
    println!("{:?}", output);

}


