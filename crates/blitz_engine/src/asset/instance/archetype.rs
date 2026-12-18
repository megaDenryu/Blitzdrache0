//! @explain @contract @purpose @see インスタンス群の原型。詳細段番号順に並んだ非空のメッシュLOD列であり、先頭が最詳細である。
//! マテリアルを持たないのは、群の全個体が共有するマテリアルを外側の描画対象データが持つためである。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「インスタンス群の表現」

use super::error::インスタンス群の生成Error;
use crate::asset::メッシュデータdef::メッシュデータ;
use crate::個体詳細段;

/// @contract 詳細段番号がu8に収まる上限。これを超える詳細段数は詳細段の順序を番号で表せない。
const 詳細段数の上限: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub struct 原型 {
    詳細段一覧: Vec<メッシュデータ>,
}

impl 原型 {
    /// @contract @purpose 個体はスキニングの対象にしないため、スキン頂点属性を持つ詳細段を受け入れない。
    /// この境界で拒まないと、外部から与えられたバイト列の属性が誰にも読まれないまま無言で捨てられる。
    pub fn try_new(詳細段一覧: Vec<メッシュデータ>) -> Result<Self, インスタンス群の生成Error> {
        if 詳細段一覧.is_empty() {
            return Err(インスタンス群の生成Error::原型詳細段なし);
        }
        if 詳細段一覧.len() > 詳細段数の上限 {
            return Err(インスタンス群の生成Error::原型詳細段数過大 { 詳細段数: 詳細段一覧.len() });
        }
        for (詳細段番号, 詳細段) in 詳細段一覧.iter().enumerate() {
            if 詳細段.スキン頂点属性一覧.is_some() {
                return Err(インスタンス群の生成Error::原型詳細段にスキン頂点属性がある { 詳細段番号 });
            }
        }
        Ok(Self { 詳細段一覧 })
    }

    pub fn 詳細段一覧(&self) -> &[メッシュデータ] {
        &self.詳細段一覧
    }

    pub fn 詳細段数(&self) -> usize {
        self.詳細段一覧.len()
    }

    /// @contract @coupled 最も粗い詳細段。詳細段数が1以上かつ詳細段数の上限以下であることを生成時に確認してあるため、この番号は必ず作れる。
    pub fn 最も粗い詳細段(&self) -> 個体詳細段 {
        let 番号 = u8::try_from(self.詳細段一覧.len() - 1).unwrap_or_else(|_| panic!("原型の詳細段数が詳細段番号の上限に収まるという不変条件に違反した"));
        個体詳細段::from番号(番号)
    }

    pub fn 最詳細メッシュ(&self) -> &メッシュデータ {
        match self.詳細段一覧.first() {
            Some(メッシュ) => メッシュ,
            None => panic!("原型は1段以上を持つ不変条件に違反した"),
        }
    }
}
