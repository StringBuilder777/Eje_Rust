fn better_than_average(class_points: &[u16], your_points: u16) -> bool {
    let sum: u16 = class_points.iter().sum();
    let pro = sum as f32/ class_points.len() as f32;

    if your_points as f32> pro{
        true
    }else{
        false
    }
}