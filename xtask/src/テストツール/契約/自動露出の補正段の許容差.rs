//! 自動露出の検収が、目標補正段のCPU正本とGPUの写しの差を許容(EV)と比べ、許容ちょうどで通り、許容を超えたら上限の超過として落とすことを守る。
//! 参照: README.md「cargo xtask auto-exposure」(CPU正本とGPUの写しの照合)

#![allow(clippy::unwrap_used)]

use crate::自動露出::補正段の許容差::{check近さ, 許容する段の差};

#[test]
fn 目標補正段のCPU正本とGPUの写しの差が許容ちょうどなら合格にする() {
    let 差ちょうど = format!("{}", -許容する段の差);
    assert!(check近さ("0.0", &差ちょうど).is_ok(), "差{差ちょうど}が落ちた");
}

#[test]
fn 目標補正段の差が許容を超えたら上限の超過として不合格にする() {
    let 誤り = check近さ("0.0", "-0.00002").unwrap_err().to_string();
    assert!(誤り.contains("上限"), "許容超過の理由になっていない: {誤り}");
}
