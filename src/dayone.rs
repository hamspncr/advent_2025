use std::fs;

struct Dial {
    size: i32,
    current: i32,
    password_one: i32,
    password_two: i32,
    rotations: Vec<i32>,
}

impl Dial {
    fn new(size: i32, current: i32, rotations: Vec<i32>) -> Self {
        Self {
            size,
            current,
            password_one: 0,
            password_two: 0,
            rotations,
        }
    }

    fn apply_rotations(&self, count: u32) -> Self {
        let mut new_current = self.current;
        let mut new_password_one = self.password_one;
        let mut new_password_two = self.password_two;

        for i in 0..count {
            let value = self.rotations[i as usize];

            new_password_two += (value / self.size).abs();

            let prev = new_current;
            new_current += value % self.size;

            let is_right_rotation_and_crossed_zero = value > 0 && new_current >= 100;
            let is_left_rotation_and_crossed_zero = prev != 0 && value < 0 && new_current <= 0;
            if is_right_rotation_and_crossed_zero || is_left_rotation_and_crossed_zero {
                new_password_two += 1;
            }

            new_current = new_current.rem_euclid(self.size);
            if new_current == 0 {
                new_password_one += 1;
            }
        }

        let new_rotations: Vec<i32> = self
            .rotations
            .clone()
            .into_iter()
            .skip(count as usize)
            .collect();

        Self {
            size: self.size,
            current: new_current,
            password_one: new_password_one,
            password_two: new_password_two,
            rotations: new_rotations,
        }
    }
}

fn get_rotations() -> Vec<i32> {
    let mut rots: Vec<i32> = vec![];

    let contents = fs::read_to_string("./inputs/day_one.txt").expect("day_one.txt missing");
    for line in contents.lines() {
        if line.is_empty() {
            break;
        }

        let mut chars = line.chars();

        let dir = chars.next().unwrap();
        let val: i32 = chars.as_str().parse().unwrap();

        let rot = match dir {
            'L' => -val,
            'R' => val,
            _ => {
                break;
            }
        };

        rots.push(rot);
    }

    rots
}

pub fn sol() -> (i32, i32) {
    let dial = Dial::new(100, 50, get_rotations());

    let dial_result = dial.apply_rotations(dial.rotations.len() as u32);
    (dial_result.password_one, dial_result.password_two)
}
