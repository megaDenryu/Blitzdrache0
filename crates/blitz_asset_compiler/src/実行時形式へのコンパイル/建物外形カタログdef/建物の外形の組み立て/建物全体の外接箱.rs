//! @explain 展開済みの部品配置を走査し、建物全体の外接箱へ畳む。

use blitz_assembly::{群ローカルの箱, 部品ごとの配置List};

use super::super::error::建物外形カタログの構築Error;
use super::super::建物定義の材料def::建物定義の材料;
use super::部品の外形def::部品の外形;

pub(super) fn try_建物全体の箱を作る(材料: &建物定義の材料, 部品一覧: &[部品の外形], 配置表: &部品ごとの配置List) -> Result<群ローカルの箱, 建物外形カタログの構築Error> {
    let mut 全体: Option<群ローカルの箱> = None;
    for 置いた1件 in 配置表.置いた順() {
        let 部品 = 部品一覧.iter().find(|部品| &部品.識別子 == 置いた1件.識別子()).ok_or_else(|| 建物外形カタログの構築Error::置いた部品の外形が無い {
            建物定義: 材料.識別子の文字列().to_string(),
            部品: 置いた1件.識別子().文字列().to_string(),
        })?;
        let 箱 = 部品.境界箱.calc配置で写した群ローカルの箱(&置いた1件.配置());
        全体 = Some(match 全体 {
            Some(現在) => 現在.相手を含む箱(&箱),
            None => 箱,
        });
    }
    全体.ok_or_else(|| 建物外形カタログの構築Error::建物が空 {
        建物定義: 材料.識別子の文字列().to_string()
    })
}
