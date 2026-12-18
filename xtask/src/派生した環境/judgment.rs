//! @explain 派生表現報告の全項目の判定。受け取るのは読み取った報告、返すのは判定の要約か最初に見つけた違反である。
//!
//! 見るのは7つである。検証層の指摘・定数環境の解析解との一致・全テクセルの健全性・粗さを上げたときの
//! ばらつきの単調な減り・最詳細段が遠方環境の複製であること・面境界の連続性・代表テクセルのCPU正本との一致である。

#[path = "judgment/analytic.rs"]
mod analytic;
#[path = "judgment/representative.rs"]
mod representative;
#[path = "judgment/soundness.rs"]
mod soundness;

use super::rows::報告;
use super::thresholds::検証層が有効な語;
use crate::acceptance::{判定Error, 判定の名前};

const 検証層の行: 判定の名前 = 判定の名前::from定数("報告の検証層の行");

pub(super) struct 判定 {
    pub(super) 代表テクセル数: usize,
    pub(super) 最大相対誤差: f64,
    pub(super) 定数環境の最大相対誤差: f64,
    pub(super) 面境界の角あたりの最大変化: f64,
    pub(super) 検証の告知: String,
}

impl 判定 {
    pub(super) fn to要約(&self, 報告: &報告) -> String {
        format!(
            "定数環境で拡散照度が円周率×放射輝度・鏡面畳込みが全粗さ段とも放射輝度そのものになり(最大相対誤差{:.3e})、粗さを上げるほど{}段のばらつきが単調に減り、最詳細段が遠方環境とバイト一致し、面境界の相対差に一辺を掛けた値の最大が{:.3}で、代表{}テクセルがCPU正本と一致した(最大相対誤差{:.3e})。{}",
            self.定数環境の最大相対誤差,
            報告.分散.len(),
            self.面境界の角あたりの最大変化,
            self.代表テクセル数,
            self.最大相対誤差,
            self.検証の告知
        )
    }
}

pub(super) fn check全項目(報告: &報告) -> Result<判定, 判定Error> {
    let 検証の告知 = check検証(報告)?;
    let 定数環境の最大相対誤差 = analytic::check定数環境(報告)?;
    soundness::check健全性(報告)?;
    analytic::checkばらつきの単調な減り(報告)?;
    soundness::check最詳細段の複製(報告)?;
    let 面境界の角あたりの最大変化 = soundness::check面境界(報告)?;
    let 最大相対誤差 = representative::check代表テクセル(報告)?;
    Ok(判定 {
        代表テクセル数: 報告.代表.len() + 報告.反射率積分表代表.len(),
        最大相対誤差,
        定数環境の最大相対誤差,
        面境界の角あたりの最大変化,
        検証の告知,
    })
}

/// @purpose 層が無い機材の0件を有効な機材の0件と読み違えないよう、状況の語を告知へ載せる。
fn check検証(報告: &報告) -> Result<String, 判定Error> {
    let Some((状況, 件数)) = &報告.検証 else {
        return Err(検証層の行.あるはずのものが無い破れ());
    };
    判定の名前::from組み立てた文字列(format!("検証層の指摘(状況={状況})")).check零件であること(*件数)?;
    if 状況 != 検証層が有効な語 {
        return Ok(format!("検証層は{状況}のため指摘0件は保証にならない"));
    }
    Ok("検証層は有効で指摘0件だった".to_string())
}
