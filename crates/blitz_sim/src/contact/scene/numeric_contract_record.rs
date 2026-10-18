//! Issue #59が求める数値契約の診断の計器。合否は判定せず、表を作るだけである。
//! 走査は5つある(第4段階の許容差依存の診断は子モジュール`許容差依存`が持つ)。坂の境界(傾きの正接と鉛直軸まわりの回しの組)、世界内の平行移動、解法の許容差、
//! 分類が1つの条件だけで分かれた対が分岐する細分の探索、および細分ごとの円錐の比と再構成された速さの振れである。
//! どの走査も、単精度の本番の経路と倍精度の参照計算を同じ細分の同じ地点で並べて綴る。
//! 判定する検査は`坂tests`と`許容差の境界tests`が持ち、この計器はそれらの閾値も場面も動かさない。
//! 実行は `cargo test -p blitz_sim --release <試験名> -- --ignored --nocapture` である。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#![cfg(test)]

#[path = "numeric_contract_record/倍精度の読み取り.rs"]
mod 倍精度の読み取り;
#[path = "numeric_contract_record/内訳の行.rs"]
mod 内訳の行;
#[path = "numeric_contract_record/単精度の読み取り.rs"]
mod 単精度の読み取り;
#[path = "numeric_contract_record/振動の走査.rs"]
mod 振動の走査;
#[path = "numeric_contract_record/粘着の候補の読み取りdef.rs"]
mod 粘着の候補の読み取りdef;
#[path = "numeric_contract_record/許容差依存.rs"]
mod 許容差依存;
