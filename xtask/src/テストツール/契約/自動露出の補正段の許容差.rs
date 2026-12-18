//! @contract @purpose @see 自動露出の検収が、目標補正段のCPU正本とGPUの写しの差を許容(EV)と比べ、許容ちょうどで通り、許容を超えたら上限の超過として落とすことを守る。
//! 許容(EV)の根拠は、整数の中間値が一致した後に残る単精度の除算と合成の丸めの余地であり、実測差1.9e-6 EVに対する約5.24倍の余裕である(`xtask/src/自動露出/補正段の許容差.rs` の定数の説明)。
//! 参照: README.md「cargo xtask auto-exposure」(CPU正本とGPUの写しの照合)

#![allow(clippy::unwrap_used)]

use crate::自動露出::補正段の許容差::{check近さ, 許容する段の差};

#[test]
fn 目標補正段のcpu正本とgpuの写しの差が許容ちょうどなら合格にし許容を超えたら上限の超過として不合格にする() {
    let 差ちょうど = format!("{}", -許容する段の差);
    assert!(check近さ("0.0", &差ちょうど).is_ok(), "許容ちょうどの差{差ちょうど}が落ちた");

    let 誤り = check近さ("0.0", "-0.00002").unwrap_err().to_string();
    assert!(誤り.contains("上限"), "許容を超えた差が上限の超過の理由になっていない: {誤り}");
}
