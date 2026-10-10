//! `--indirect-probe <条件>`の解析。担当する工程は「1つの語を遠方環境の検収条件へ直す」ことであり、
//! 受け取るのは引数イテレータ、返すのは条件である。
//!
//! 知らない語を既定の条件へ落とさず失敗にするのは、文字列の誤りが「別の条件で通った検収」になるためである。

use std::slice::Iter;

use super::value_args::try_次の値を読む;
use super::起動引数の解析Error;
use crate::reports::indirect_probe::遠方環境の検収条件;

pub(super) fn try_引数を処理する(引数: &mut Iter<String>) -> Result<遠方環境の検収条件, 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, "--indirect-probe", 起動引数の解析Error::遠方環境の検収条件不正)?;
    遠方環境の検収条件::from語(値.as_str()).ok_or_else(|| 起動引数の解析Error::遠方環境の検収条件不正(format!("diffuse・specular-level・specular-faceのどれでもない: {値}")))
}
