use crate::parser;
use crate::parser::Item;
use std::collections::HashMap;
pub fn part_one() -> u32 {
    let input = parser::parse("day1");
    let mut my_map: HashMap<Item, u32> =
        input
            .iter()
            .cloned()
            .fold(HashMap::new(), |mut map, value| {
                *map.entry(value).or_insert(0) += 1;
                map
            });

    let max1 = my_map
        .clone()
        .into_iter()
        .max_by_key(|(_key, value)| *value);
    let Some((key, _value)) = max1 else { todo!() };
    // dbg!(&key);
    // dbg!(value);
    my_map.remove_entry(&key);
    let max2 = my_map
        .clone()
        .into_iter()
        .max_by_key(|(_key, value)| *value);
    let Some((key2, _value2)) = max2 else { todo!() };
    my_map.remove_entry(&key2);

    let max3 = my_map
        .clone()
        .into_iter()
        .max_by_key(|(_key, value)| *value);
    let Some((key3, _value3)) = max3 else { todo!() };
    // dbg!(key3);
    let Item::Num(n1) = key else { unreachable!() };
    let Item::Num(n2) = key2 else { unreachable!() };
    let Item::Num(n3) = key3 else { unreachable!() };
    let product = n1 * n2 * n3;
    // dbg!(&product);
    product
}

pub fn part_two() -> u32 {
    let input = parser::parse("day1");
    let mut my_map: HashMap<Item, u32> =
        input
            .iter()
            .cloned()
            .fold(HashMap::new(), |mut map, value| {
                *map.entry(value).or_insert(0) += 1;
                map
            });

    let max1 = my_map
        .clone()
        .into_iter()
        .min_by_key(|(_key, value)| *value);
    let Some((key, _value)) = max1 else { todo!() };
    // dbg!(&key);
    // dbg!(value);
    my_map.remove_entry(&key);
    let max2 = my_map
        .clone()
        .into_iter()
        .min_by_key(|(_key, value)| *value);
    let Some((key2, _value2)) = max2 else { todo!() };
    my_map.remove_entry(&key2);

    let max3 = my_map
        .clone()
        .into_iter()
        .min_by_key(|(_key, value)| *value);
    let Some((key3, _value3)) = max3 else { todo!() };
    // dbg!(key3);
    let Item::Num(n1) = key else { unreachable!() };
    let Item::Num(n2) = key2 else { unreachable!() };
    let Item::Num(n3) = key3 else { unreachable!() };
    let product = n1 * n2 * n3;
    // dbg!(&product);
    product
}
