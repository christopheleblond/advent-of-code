use std::collections::HashMap;

pub fn run(inputs: String) -> u32 {
    println!("Run 01 : ...");

    let mut occ = HashMap::new();

    for line in inputs.split_terminator('\n') {
        let val = line.parse::<u32>().unwrap();
        let n = *occ.entry(val).or_insert(0);
        occ.insert(val, n + 1);
    }

    let mut occ_list = Vec::new();

    for (val, n) in occ.iter() {
        occ_list.push((val, n));
    }

    occ_list.sort_by(|a, b| b.1.cmp(a.1));

    if occ_list.len() < 3 {
        return 0;
    }

    occ_list[0].0 * occ_list[1].0 * occ_list[2].0
}

pub fn run2(inputs: String) -> u32 {
    println!("Part 2");
    let mut occ = HashMap::new();

    for line in inputs.split_terminator('\n') {
        let val = line.parse::<u32>().unwrap();
        let n = *occ.entry(val).or_insert(0);
        occ.insert(val, n + 1);
    }

    let mut occ_list = Vec::new();

    for (val, n) in occ.iter() {
        occ_list.push((val, n));
    }

    occ_list.sort_by(|a, b| a.1.cmp(b.1));

    if occ_list.len() < 3 {
        return 0;
    }

    occ_list[0].0 * occ_list[1].0 * occ_list[2].0
}
