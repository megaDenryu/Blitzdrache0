//! インスタンス群の原型。段番号順に並んだ非空のメッシュLOD列であり、先頭が最詳細である。
//! マテリアルを持たないのは、群の全個体が共有するマテリアルを外側の描画対象データが持つためである。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「インスタンス群の表現」

use super::error::インスタンス群の生成Error;
use crate::asset::mesh_data::メッシュデータ;
use crate::個体詳細段;

/// 段番号がu8に収まる上限。これを超える段数は段の順序を番号で表せない。
const 段数の上限: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub struct 原型 {
    段一覧: Vec<メッシュデータ>,
}

impl 原型 {
    /// 個体はスキニングの対象にしないため、スキン頂点属性を持つ段を受け入れない。
    /// この境界で拒まないと、外部から与えられたバイト列の属性が誰にも読まれないまま無言で捨てられる。
    pub fn try_new(段一覧: Vec<メッシュデータ>) -> Result<Self, インスタンス群の生成Error> {
        if 段一覧.is_empty() {
            return Err(インスタンス群の生成Error::原型段なし);
        }
        if 段一覧.len() > 段数の上限 {
            return Err(インスタンス群の生成Error::原型段数過大 { 段数: 段一覧.len() });
        }
        for (段番号, 段) in 段一覧.iter().enumerate() {
            if 段.スキン頂点属性一覧.is_some() {
                return Err(インスタンス群の生成Error::原型段にスキン頂点属性がある { 段番号 });
            }
        }
        Ok(Self { 段一覧 })
    }

    pub fn 段一覧(&self) -> &[メッシュデータ] {
        &self.段一覧
    }

    pub fn 段数(&self) -> usize {
        self.段一覧.len()
    }

    /// 最も粗い段。段数が1以上かつ段数の上限以下であることを生成時に確かめてあるため、この番号は必ず作れる。
    pub fn 最粗段(&self) -> 個体詳細段 {
        let 番号 = u8::try_from(self.段一覧.len() - 1).unwrap_or_else(|_| panic!("原型の段数が段番号の上限に収まるという不変条件に違反した"));
        個体詳細段::番号から生成する(番号)
    }

    pub fn 最詳細メッシュ(&self) -> &メッシュデータ {
        match self.段一覧.first() {
            Some(メッシュ) => メッシュ,
            None => panic!("原型は1段以上を持つ不変条件に違反した"),
        }
    }
}
