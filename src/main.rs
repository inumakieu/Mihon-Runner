mod interpreter;
mod parser;
mod types;
mod utils;

use parser::{
    class::{get_name_of_class, parse_class_data},
    header::parse_header_item,
    ids::{
        parse_class_defs_array, parse_field_id_array, parse_ids_array, parse_method_id_array,
        parse_proto_id_array,
    },
    strings::parse_strings,
};
use std::fs::read;
use types::DexContainer;

use crate::{
    interpreter::interpreter::Interpreter, parser::strings::parse_string_at_offset,
    types::DexClass, utils::save_class_to_file,
};

fn main() {
    let path = std::env::args().nth(1).expect("no path given");
    let filter = std::env::args().nth(2);
    let mut bytes = read(&path).expect("File not found.");
    let original_bytes = bytes.clone();

    println!("Filter -> {:?}", &filter);

    // Header
    println!("Parsing header.");
    let header_item = parse_header_item(&mut bytes);
    println!("Magic: {:?}", String::from_utf8_lossy(&header_item.magic));

    // IDs
    println!("Parsing string_id_items.");
    let string_id_items = parse_ids_array(&mut bytes, header_item.string_ids_size);

    println!("Parsing type_id_items.");
    let type_id_items = parse_ids_array(&mut bytes, header_item.type_ids_size);

    println!("Parsing proto_id_items.");
    let proto_id_items = parse_proto_id_array(&mut bytes, header_item.proto_ids_size);

    println!("Parsing field_id_items.");
    let field_id_items = parse_field_id_array(&mut bytes, header_item.field_ids_size);

    println!("Parsing method_id_items.");
    let method_id_items = parse_method_id_array(&mut bytes, header_item.method_ids_size);

    println!("Parsing class_defs.");
    let class_defs = parse_class_defs_array(&mut bytes, header_item.class_defs_size);

    let container = DexContainer {
        header_item: header_item.clone(),
        string_id_items: string_id_items.clone(),
        type_id_items: type_id_items.clone(),
        proto_id_items: proto_id_items.clone(),
        field_id_items: field_id_items.clone(),
        method_id_items: method_id_items.clone(),
        class_defs_items: class_defs.clone(),
    };

    // Data section
    let data = &original_bytes
        [(header_item.data_off as usize)..(header_item.data_off + header_item.data_size) as usize];

    let mut classes: Vec<DexClass> = Vec::new();
    for class_def in &class_defs {
        if class_def.class_data_off == 0 {
            continue;
        }

        let name = get_name_of_class(
            class_def.class_idx as usize,
            data,
            &header_item,
            &type_id_items,
            &string_id_items,
        );
        let super_class = get_name_of_class(
            class_def.superclass_idx as usize,
            data,
            &header_item,
            &type_id_items,
            &string_id_items,
        );

        if name.contains(&filter.clone().unwrap_or_default()) {
            println!("Parsing class -> {}", name);
            let dex_class = parse_class_data(data, class_def, &container);
            classes.push(dex_class.clone());

            println!("Saving class -> {}", name);
            save_class_to_file(&dex_class, &dex_class.name).expect("Saving class to file failed.");
        }
    }

    // Interpret
    let mut interpreter = Interpreter::new();
    interpreter.interpret(&classes.as_slice(), &container, data);

    // Dump strings
    parse_strings(data, &container.string_id_items, &container.header_item);
}
