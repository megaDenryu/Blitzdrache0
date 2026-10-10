//! Issue #103の段階C(一次計測)の計器。親の2026-09-13の指示で置いた4本を1つの木にまとめる。
//! 段階Aと段階Bの計器と同じ場面(細分16本の正接0.55・静止摩擦係数0.6・受理1倍)を読むため親の木の下に置くが、
//! 親の`mod.rs`のモジュールの宣言が100行を超えたため、この木へ分けた。
//! 4本の入口と測るものを書く。
//! 第1手(`perturbation_control_window`)は、同じ窓を3つの対(本番と本番、本番と姿勢を摂動した本番、本番と
//! 代わりの捨て方)で走らせ、円錐の比の差を細分ごとに対で綴る。走行ごとの非決定性が無いことの根拠になる。
//! 第2手(`discarded_direction_census_run`)は、本番だけを9600細分走らせ、本番が右辺の判定で捨てている向きの
//! 相対固有値と右辺と許容差の比と剛体へ入る補正を集める。
//! 第3手(`carried_state_window`)は、細分0の終わりに次の細分へ持ち越される状態をビット列で突き合わせ、
//! 錨からの接線変位の合計も綴る。
//! 第4手(`reconstruction_window`)は、速度の再構成の前と後を分けて書き出し、配置の表現の1刻みが速度でいくつになるかを
//! 並べて置く。
//! 第5手(`long_run_window`)は、本番だけを2本、片方の初期の姿勢へ単精度の1刻みの摂動を入れて9600細分進め、
//! 円錐の比の差が過去の最大を更新した細分と、どちらかが円錐を超えた細分を綴る。
//! 第6手(`discrete_mark_divergence`)は、段階Bの窓で離散の印(特徴の識別・錨の置き直し・滑走中・履歴の項目)が
//! 最初に食い違う細分を探し、細分0で2つの走行が捨てた向きの本数を綴る。
//! 第7手(`first_substep_only_window`)は、代わりの捨て方を細分0でだけ適用した変種を9600細分進め、円錐を超えるかを
//! 綴る。くり返しが効いているのかを分ける。
//! 第8手(`rule_switch_trace`)は、素の本番と変種と本命の3本を細分0から細分5まで並べ、その細分で当てた判定と、
//! 捨てた向きの本数の内訳(この求解の答えと、同じ配置へ本番の規則を当てた答えの両方)と、反復零の比を12桁で綴る。
//! どれも合否を判定しない。本番の判定と閾値と既定は1つも変えていない。
//! 参照: `_doc/計測/剛体の接触の静止摩擦の許容差依存の診断_2026-09-09.md`

#![cfg(test)]

#[path = "stage_c_probes/carried_state_window.rs"]
mod carried_state_window;
#[path = "stage_c_probes/discrete_mark_divergence.rs"]
mod discrete_mark_divergence;
#[path = "stage_c_probes/first_substep_only_window.rs"]
mod first_substep_only_window;
#[path = "stage_c_probes/long_run_window.rs"]
mod long_run_window;
#[path = "stage_c_probes/perturbation_control_window.rs"]
mod perturbation_control_window;
#[path = "stage_c_probes/reconstruction_window.rs"]
mod reconstruction_window;
#[path = "stage_c_probes/ulp_perturbation.rs"]
mod ulp_perturbation;
#[path = "stage_c_probes/ビットの比較.rs"]
mod ビットの比較;
#[path = "stage_c_probes/一細分の再構成の読み取りdef.rs"]
mod 一細分の再構成の読み取りdef;
#[path = "stage_c_probes/再構成の対の行.rs"]
mod 再構成の対の行;
#[path = "stage_c_probes/再構成の床.rs"]
mod 再構成の床;
#[path = "stage_c_probes/姿勢の摂動.rs"]
mod 姿勢の摂動;
#[path = "stage_c_probes/対にした二つの走行def.rs"]
mod 対にした二つの走行def;
#[path = "stage_c_probes/捨てた向きの総数調べの走行.rs"]
mod 捨てた向きの総数調べの走行;
#[path = "stage_c_probes/本番が右辺の判定で捨てた向きの集まりdef.rs"]
mod 本番が右辺の判定で捨てた向きの集まりdef;
#[path = "stage_c_probes/条件の悪い向きの集まりdef.rs"]
mod 条件の悪い向きの集まりdef;
#[path = "stage_c_probes/条件の悪い向き一本の読み取りdef.rs"]
mod 条件の悪い向き一本の読み取りdef;
#[path = "stage_c_probes/細分の終わりに持ち越される状態def.rs"]
mod 細分の終わりに持ち越される状態def;
#[path = "stage_c_probes/規則の切り替えの追跡.rs"]
mod 規則の切り替えの追跡;
#[path = "stage_c_probes/長い走行の溜まりdef.rs"]
mod 長い走行の溜まりdef;
