//! How the player's hand and body look: the held weapon's place and size, and a pose for each spell.
//! Written for this mod; it takes over nothing from WynnHandScale or WynnAnimated.
use crate::settings::number;
use mod_api::{BlockEntityDrawContext, ClientHost, ItemDisplayContext, ItemStack, FrameModelPoseEdit, HandRender, PartPose};

/// Moves the held weapon as the settings say. False when they leave it alone.
pub fn moved(host: &dyn ClientHost) -> bool {
    number(host, "hand_scale") != 100.0
        || ["hand_x", "hand_y", "hand_z", "hand_pitch", "hand_yaw", "hand_roll"].iter().any(|key| number(host, key) != 0.0)
}

pub fn hand(host: &dyn ClientHost, render: &mut HandRender<'_>) {
    let read = |key: &str| number(host, key) as f32;
    let turn = ["hand_pitch", "hand_yaw", "hand_roll"].map(read);
    let scale = read("hand_scale") / 100.0;
    // The game turns and scales about the eye, where a change of size can't be seen.
    let moved = turned_about(HAND, turn, scale);
    render.scale *= scale;
    for (i, key) in ["hand_x", "hand_y", "hand_z"].iter().enumerate() {
        render.translation[i] += read(key) / 100.0 + HAND[i] - moved[i];
        render.rotation[i] += turn[i];
    }
}

/// Where the game holds an item before the eye, in blocks.
const HAND: [f32; 3] = [0.56, -0.52, -0.72];

/// Where `at` ends up when scaled and then turned by roll, yaw and pitch in degrees.
fn turned_about(at: [f32; 3], [pitch, yaw, roll]: [f32; 3], scale: f32) -> [f32; 3] {
    let [x, y, z] = at.map(|v| v * scale);
    let (s, c) = roll.to_radians().sin_cos();
    let (x, y) = (x * c - y * s, x * s + y * c);
    let (s, c) = yaw.to_radians().sin_cos();
    let (x, z) = (x * c + z * s, z * c - x * s);
    let (s, c) = pitch.to_radians().sin_cos();
    [x, y * c - z * s, y * s + z * c]
}

/// Draws a dropped item lying on the ground, turned its own way.
pub fn lie(draw: &mut dyn BlockEntityDrawContext, stack: &ItemStack, turn: f32) -> bool {
    draw.push();
    draw.translate([0.0, 0.03, 0.0]);
    draw.rotate_about([0.0, 1.0, 0.0], turn.to_degrees(), [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
    let drawn = draw.item(stack, ItemDisplayContext::Ground, None, 0);
    draw.pop();
    drawn
}

/// How far the arms and the body turn at the height of a spell: x, y and z of the right arm, of the
/// left arm, and of the body, in radians.
const SPELLS: [[[f32; 3]; 3]; 4] = [
    // Both hands thrust forward.
    [[-1.7, -0.35, 0.0], [-1.7, 0.35, 0.0], [0.15, 0.0, 0.0]],
    // Arms thrown back, as for a leap.
    [[0.9, 0.0, 0.5], [0.9, 0.0, -0.5], [0.35, 0.0, 0.0]],
    // The weapon goes overhead.
    [[-2.9, 0.0, 0.15], [-0.6, 0.4, 0.0], [-0.12, 0.25, 0.0]],
    // Arms spread wide.
    [[-0.3, 0.0, 1.5], [-0.3, 0.0, -1.5], [0.0, 0.0, 0.0]],
];
const LASTS: f32 = 0.6;

/// Poses a player model `seconds` after spell `spell` was cast. False once that is over.
pub fn cast(model: &mut FrameModelPoseEdit, spell: usize, seconds: f32) -> bool {
    let done = seconds / LASTS;
    let Some(turns) = SPELLS.get(spell).filter(|_| (0.0..1.0).contains(&done)) else { return false };
    // Quickly up, slowly back.
    let much = if done < 0.25 { done / 0.25 } else { 1.0 - (done - 0.25) / 0.75 };
    let much = much * much * (3.0 - 2.0 * much);
    for (part, turn) in ["right_arm", "left_arm", "body"].into_iter().zip(turns) {
        let Some(mut pose) = model.pose_by_name(part) else { continue };
        turned(&mut pose, turn, much);
        model.set_pose_by_name(part, pose);
    }
    true
}

fn turned(pose: &mut PartPose, turn: &[f32; 3], much: f32) {
    pose.x_rot += turn[0] * much;
    pose.y_rot += turn[1] * much;
    pose.z_rot += turn[2] * much;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_keeps_the_distance_from_the_eye() {
        let length = |v: [f32; 3]| v.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((length(turned_about(HAND, [30.0, -50.0, 170.0], 0.5)) - length(HAND) * 0.5).abs() < 1e-5);
        assert_eq!(turned_about([0.0, 1.0, 0.0], [90.0, 0.0, 0.0], 1.0).map(f32::round), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn a_spell_poses_the_arms_and_lets_go() {
        let rest = PartPose::default();
        let mut model = FrameModelPoseEdit::new(vec![("right_arm".to_owned(), rest, rest)]);
        assert!(cast(&mut model, 0, LASTS * 0.25));
        assert!((model.pose_by_name("right_arm").unwrap().x_rot + 1.7).abs() < 1e-4);
        assert!(!cast(&mut model, 0, LASTS));
        assert!(!cast(&mut model, 9, 0.1));
    }
}
