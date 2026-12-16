use anyhow::Result;

pub fn main() -> Result<()> {
    let input = "ovrvgogrovygooyoggoyyygvyvgogorygrggooyogyrrvggggroogggogrvvgggyvygvogrvvooovggryoooggorgogoygrrrrogvoooyovvvoorvyggyygrooogoooyygyygyvrrvyovgryvggvoryyogvvovyvgryorrrggovygvyvyorrogoroovvyoggyoyyoyovvgovoorgvrrrgooogvgvyrvvvoyyggyvgrvgvryyoyyryvggvrvoryogggogroogvygyorgyyyogrygogyyvoogrgvggoovvgoovygrggyoyrrvogooyrgygogygggogoyvyovoggryvogyovyorggggoggrygooyyooyyygryrvgogggovoororggyogorygggvyryrogoyovgyrvoygogoyvrvvyooyooogvoovvvyoogrroovorrgooggggggovrgoovooryvyyryrorvgvyrgrgrgooygygorogygggovyrvygogyygrrrgggygrooorgovygoryyoyoooyvgygvrvrvgoyoyogygrogyogrogoyvgoroggygvgvoroyvroyrgvoyorrorroygrgovgvooyrrvyrrvgvyovyyoryogrygrrgvygogvyrogvvogyovoygrgvoyggoogovyyygyvyroryrvvvyyyorvygooggrvggrryoyvrrrrgygyoroorgrygyrrgrvgovyoooygrroovyvogyvvvrgvryggyyggryoovyvygrryoroggvrygggoogogyvyrgoggrgoyorrggvgorgvorrorogrovvvoyyygogvggrovvyyvrooyygoygryrgrgrgyogvogoggyovovovrrygrvoogyvrgyvrryvyoyygvvyogyryroyrryvogvogvygyyrvgoovrgoogygyyvogoovorrgyyyyvgggvrovgooovvrororvvoyrvogvgovovryvgygoygogggggvgvygooyovyr";

    let answer = day_two_pt1(input);
    println!("Day Two Part 1 answer: {answer}");

    let answer_pt2 = day_two_pt2(input);
    println!("Day Two Part 2 answer: {answer_pt2}");

    Ok(())
}

fn day_two_pt1(input: &str) -> i32 {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let waypoints_len = waypoints.len();
    let mut total_distance = 0;
    let mut current_waypoint_position = 0;

    for target in input.chars() {
        let next_waypoint_position = waypoints
            .iter()
            .position(|&waypoint| waypoint == target)
            .expect("Invalid waypoint");

        let raw_distance =
            (next_waypoint_position + waypoints_len - current_waypoint_position) % waypoints_len;
        let normalised_distance = if raw_distance == 0 {
            waypoints_len
        } else {
            raw_distance
        };

        total_distance += normalised_distance;
        current_waypoint_position = next_waypoint_position;
    }

    // println!("Total distance: {total_distance}");

    return total_distance.try_into().unwrap();
}

fn day_two_pt2(input: &str) -> i32 {
    //  println!("Input: {input}");

    // sort the letters to maximize the distance traveled, then run through part 1 logic

    // rybryb => rrbbyy
    // vrvbvg => rvvvbg

    let mut chars: Vec<char> = input.chars().collect();

    chars.sort_by_key(|&c| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => panic!("Invalid waypoint"),
    });

    let sorted_input: String = chars.into_iter().collect();
    // println!("Sorted input: {sorted_input}");

    let res = day_two_pt1(&sorted_input);
    return res;
}

#[cfg(test)]
mod tests {
    mod part1 {
        use super::super::day_two_pt1;

        #[test]
        fn test_day_two_pt1_eg_a() {
            let test_in = "roygbv";
            let output = day_two_pt1(test_in);
            assert_eq!(output, 11);
        }

        #[test]
        fn test_day_two_pt1_eg_b() {
            let test_in = "vbgyor";
            let output = day_two_pt1(test_in);
            assert_eq!(output, 30);
        }

        #[test]
        fn test_day_two_pt1_eg_c() {
            let test_in = "vvvvvv";
            let output = day_two_pt1(test_in);
            assert_eq!(output, 35);
        }

        #[test]
        fn test_day_two_pt1_full() {
            let test_in = "ovrvgogrovygooyoggoyyygvyvgogorygrggooyogyrrvggggroogggogrvvgggyvygvogrvvooovggryoooggorgogoygrrrrogvoooyovvvoorvyggyygrooogoooyygyygyvrrvyovgryvggvoryyogvvovyvgryorrrggovygvyvyorrogoroovvyoggyoyyoyovvgovoorgvrrrgooogvgvyrvvvoyyggyvgrvgvryyoyyryvggvrvoryogggogroogvygyorgyyyogrygogyyvoogrgvggoovvgoovygrggyoyrrvogooyrgygogygggogoyvyovoggryvogyovyorggggoggrygooyyooyyygryrvgogggovoororggyogorygggvyryrogoyovgyrvoygogoyvrvvyooyooogvoovvvyoogrroovorrgooggggggovrgoovooryvyyryrorvgvyrgrgrgooygygorogygggovyrvygogyygrrrgggygrooorgovygoryyoyoooyvgygvrvrvgoyoyogygrogyogrogoyvgoroggygvgvoroyvroyrgvoyorrorroygrgovgvooyrrvyrrvgvyovyyoryogrygrrgvygogvyrogvvogyovoygrgvoyggoogovyyygyvyroryrvvvyyyorvygooggrvggrryoyvrrrrgygyoroorgrygyrrgrvgovyoooygrroovyvogyvvvrgvryggyyggryoovyvygrryoroggvrygggoogogyvyrgoggrgoyorrggvgorgvorrorogrovvvoyyygogvggrovvyyvrooyygoygryrgrgrgyogvogoggyovovovrrygrvoogyvrgyvrryvyoyygvvyogyryroyrryvogvogvygyyrvgoovrgoogygyyvogoovorrgyyyyvgggvrovgooovvrororvvoyrvogvgovovryvgygoygogggggvgvygooyovyr";
            let output = day_two_pt1(test_in);
            assert_eq!(output, 3660);
        }
    }
    mod part2 {
        use super::super::day_two_pt2;

        #[test]
        fn test_day_two_pt2_eg_a() {
            let test_in = "rybryb";
            let output = day_two_pt2(test_in);
            assert_eq!(output, 32);
        }

        #[test]
        fn test_day_two_pt2_eg_b() {
            let test_in = "vrvbvg";
            let output = day_two_pt2(test_in);
            assert_eq!(output, 33);
        }

        #[test]
        fn test_day_two_pt2_eg_c() {
            let test_in = "groovyyoyo";
            let output = day_two_pt2(test_in);
            assert_eq!(output, 55);
        }

        #[test]
        fn test_day_two_pt2_eg_d() {
            let test_in = "roygbvroygbvroygbv";
            let output = day_two_pt2(test_in);
            assert_eq!(output, 103);
        }
    }
}
