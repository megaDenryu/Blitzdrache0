//! @explain @see @rejected マテリアル定義の型契約。エディターが持つのはエンジン材質名との対応と識別用カラーの
//! 定義までであり、実テクスチャは持たない(参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断9」)。

use serde::{Deserialize, Serialize};

use super::検証error::資源の確認Error;

/// @proof マテリアル定義とは、地表材質をエンジン側のどの材質名へ対応させるかと、三次元ビューで
/// その材質をどの識別色(#+16進6桁)で表示するかを1件ぶん持つ値のことである。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct マテリアル定義 {
    pub エンジン材質名: String,
    pub 識別色: String,
}

impl マテリアル定義 {
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        if self.エンジン材質名.trim().is_empty() {
            return Err(資源の確認Error::識別子が空);
        }
        check識別色の書式であること(&self.識別色)
    }
}

/// @contract @purpose @see "#"に16進6桁が続く書式(例: "#2d5a27")であることを確認する。純粋関数のため自由関数として
/// 置く(CLAUDE.md「自由関数の許容2条件」(a))。
fn check識別色の書式であること(値: &str) -> Result<(), 資源の確認Error> {
    let 桁部分 = 値.strip_prefix('#');
    let 書式が正しいか = 桁部分.is_some_and(|桁部分| 桁部分.len() == 6 && 桁部分.chars().all(|文字| 文字.is_ascii_hexdigit()));
    if 書式が正しいか {
        Ok(())
    } else {
        Err(資源の確認Error::色書式が不正 {
            フィールド名: "マテリアル定義.識別色",
            値: 値.to_string(),
        })
    }
}
