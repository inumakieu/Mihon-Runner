use crate::types::{DexClass, DexContainer, Instruction};
use crate::parser::strings::{self, parse_string_at_offset};

pub struct Interpreter {
    registers: [u64; 65535]
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            // for some reason there is 65535 available registers
            registers: [0; 65535]
        }
    }

    pub fn interpret(&mut self, classes: &[DexClass], container: &DexContainer, data: &[u8]) {
        let main_class = classes.iter().find(| &class | {
            if let Some(super_class) = &class.super_class {
                
                return super_class.contains("Source");
            }
            return false;
        } ).expect("No Main Class found.");

        // println!("Main Class init -> {:?}", main_class.methods["<init>"]);

        // loop through all instruction in init
        self.interpret_instructions(&main_class.methods["<init>"].instructions, container, data);
    }

    pub fn interpret_instructions(&mut self, instructions: &Vec<Instruction>, container: &DexContainer, data: &[u8]) {
        for instruction in instructions {
            match instruction {
                Instruction::ConstString { dest, string_idx } => {
                    // store idx in dst
                    self.registers[*dest as usize] = u64::from(*string_idx);
                }
                Instruction::InvokeStatic { argc, args, method_idx } => {
                    // TODO: Implement InvokeStatic
                    let method_class_string = container.method_id_to_string_offset(*method_idx as usize)
                        .map(|off| strings::parse_string_at_offset(data, off, &container.header_item, 0))
                        .unwrap_or_else(|| (0, "<unknown>".to_string()));

                    let method_string = parse_string_at_offset(data, container.string_id_items[container.method_id_items[*method_idx as usize].name_idx as usize], &container.header_item, 0);
                    

                    let null_check_string = "Lkotlin/jvm/internal/Intrinsics;checkNotNullParameter".to_string();
                    match format!("{}", method_class_string.1.clone() + &method_string.1.clone()) {
                        null_check_string => {
                            println!("Null Check.");
                        }
                        _ => {
                            println!("Method -> {}{}", method_class_string.1, method_string.1);
                        }
                    }
                }
                Instruction::InvokeDirect { argc, args, method_idx } => {
                    // TODO: Implement InvokeDirect
                    // Leu/kanade/tachiyomi/source/online/ParsedHttpSource;.<init>:()V
                    let method_class_string = container.method_id_to_string_offset(*method_idx as usize)
                        .map(|off| strings::parse_string_at_offset(data, off, &container.header_item, 0))
                        .unwrap_or_else(|| (0, "<unknown>".to_string()));

                    let method_string = parse_string_at_offset(data, container.string_id_items[container.method_id_items[*method_idx as usize].name_idx as usize], &container.header_item, 0);
                    println!("Method -> {}{}", method_class_string.1, method_string.1);
                }
                Instruction::IPutObject { src, obj, instance_field_idx } => {
                    // src might be source or destination
                    println!("Registers: {:?}", &self.registers[0..64]);
                }
                _ => {
                    assert!(false, "Instruction not implemented yet. {:?}", instruction);
                }
            }
        }
    }
}