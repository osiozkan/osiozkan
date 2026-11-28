use osisub_core::ass::{Dialogue, Script};
use osisub_core::timing::{post_process, PostOptions};
use osisub_core::vfr::Framerate;

fn dl(s: i64, e: i64, t: &str) -> Dialogue { Dialogue { start_time: s, end_time: e, text: t.into(), ..Default::default() } }
fn times(s: &Script) -> Vec<(i64, i64)> { s.dialogues().map(|d| (d.start_time, d.end_time)).collect() }
fn base() -> PostOptions { PostOptions { adjacent_gap_ms: 0, keyframes: vec![], ..Default::default() } }

#[test]
fn leadin_nonadjacent_prev() {
    let mut s = Script::from_dialogues(vec![dl(0, 5000, "a"), dl(1000, 2000, "b"), dl(5050, 6000, "c")]);
    post_process(&mut s, &PostOptions { lead_out_ms: 0, ..base() });
    println!("{:?}", times(&s));
    assert!(times(&s)[2].0 >= 5000, "C lead-in overlaps A: {:?}", times(&s));
}

#[test]
fn leadout_eats_leadin() {
    let mut s = Script::from_dialogues(vec![dl(0, 1000, "a"), dl(1250, 2000, "b")]);
    post_process(&mut s, &base());
    println!("{:?}", times(&s));
    // Aegisub: lead-in first -> B 1130, A end min(1200,1130)=1130
    assert_eq!(times(&s), vec![(0, 1130), (1130, 2000)]);
}

#[test]
fn kf_far_in_window() {
    let mut s = Script::from_dialogues(vec![dl(10000, 12000, "a")]);
    let o = PostOptions { lead_in_ms: 0, lead_out_ms: 0, keyframes: vec![9850, 10300], ..base() };
    post_process(&mut s, &o);
    println!("{:?}", times(&s));
    assert_eq!(times(&s)[0].0, 10000);
}

#[test]
fn snap_kf_typeset() {
    let fr = Framerate::cfr(24000.0 / 1001.0);
    let st = fr.time_at_start(101);
    let mut s = Script::from_dialogues(vec![dl(st, fr.time_at_start(150), "{\\pos(10,10)}SIGN")]);
    let n = osisub_core::qc::snap_to_keyframes(&mut s, &fr, &[fr.time_at(100)], 3);
    println!("{n} {:?}", times(&s));
    assert_eq!(n, 0);
}

#[test]
fn recalc_same_start() {
    let mut s = Script::from_dialogues(vec![dl(1000, 1500, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"), dl(1000, 1500, "b"), dl(2000, 3000, "c")]);
    osisub_core::batch::recalc_durations(&mut s, 15.0, 1000, 7000, 84, true, None);
    println!("{:?}", times(&s));
    assert!(times(&s)[0].1 <= 2000 - 84, "{:?}", times(&s));
}

#[test]
fn recalc_typeset_limits() {
    let mut s = Script::from_dialogues(vec![dl(1000, 1500, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"), dl(1600, 5000, "{\\pos(1,1)}SIGN")]);
    osisub_core::batch::recalc_durations(&mut s, 15.0, 1000, 7000, 84, true, None);
    println!("{:?}", times(&s));
    assert!(times(&s)[0].1 > 1600, "{:?}", times(&s));
}

#[test]
fn vfr_beyond_end() {
    // 24fps then last interval 8ms
    let mut v = String::from("# timecode format v2\n");
    for i in 0..100 { v.push_str(&format!("{}\n", (i as f64 * 1000.0 / 24.0).round() as i64)); }
    v.push_str(&format!("{}\n", (99.0f64 * 1000.0 / 24.0).round() as i64 + 8));
    let fr = Framerate::parse_timecodes(&v).unwrap();
    println!("fps {} t(110)={} t(200)={}", fr.fps(), fr.time_at(110), fr.time_at(200));
}

#[test]
fn adj_threshold_and_bias() {
    let mut s = Script::from_dialogues(vec![dl(0, 1000, "a"), dl(1300, 2000, "b")]);
    post_process(&mut s, &PostOptions { lead_in_ms: 0, lead_out_ms: 0, adjacent_gap_ms: 300, adjacent_bias: 0.0, ..base() });
    println!("bias0 {:?}", times(&s));
}
