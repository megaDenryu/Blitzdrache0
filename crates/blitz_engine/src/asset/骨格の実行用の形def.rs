//! @explain @contract @see 骨格の実行用の形を構築し、関節の列とクリップの列の不変条件を保持する。
//! 参照: `_doc/設計/骨格の実行用の形とプレハブの形式版2の実装の設計.md` の判断S3

#[path = "骨格の実行用の形def/クリップの番号def.rs"]
mod クリップの番号def;
#[path = "骨格の実行用の形def/番号付きの関節def.rs"]
mod 番号付きの関節def;
#[path = "骨格の実行用の形def/番号付きクリップdef.rs"]
mod 番号付きクリップdef;
#[path = "骨格の実行用の形def/骨の番号def.rs"]
mod 骨の番号def;
#[path = "骨格の実行用の形def/骨格の実行用の形の生成error.rs"]
mod 骨格の実行用の形の生成error;

use std::collections::BTreeMap;

use super::スキンデータdef::スキンデータ;

pub use クリップの番号def::クリップの番号;
pub use 番号付きの関節def::番号付きの関節;
pub use 番号付きクリップdef::番号付きクリップ;
pub use 骨の番号def::骨の番号;
pub use 骨格の実行用の形の生成error::骨格の実行用の形の生成Error;

/// @explain @contract 骨格の実行用の形とは、骨格のファイル1つ分の、関節の木(スキンデータ)と、関節ごとの骨の番号と、番号の付いたアニメーションクリップの列を持つ値のことである。
/// 不変条件は、関節が1つ以上あること、親の添字が自分の添字より小さいこと、骨の番号がどの2つの関節でも重ならないこと、クリップの番号がどの2つのクリップでも重ならないこと、どのクリップもジョイントのチャンネル数が関節の数と等しいことである。バインド時の回転の長さが1であることは、`静的TRS` の型が保つ。構築後は値が変わらない。
#[derive(Debug, Clone, PartialEq)]
pub struct 骨格の実行用の形 {
    スキン: スキンデータ,
    骨の番号list: Vec<骨の番号>,
    クリップlist: Vec<番号付きクリップ>,
}

impl 骨格の実行用の形 {
    /// @explain 関節の列(トポロジカル順)とクリップの列から作る。破れた不変条件の最初の1つを、どの関節かどのクリップかを持つエラーで返す。
    pub fn try_new(関節list: Vec<番号付きの関節>, クリップlist: Vec<番号付きクリップ>) -> Result<Self, 骨格の実行用の形の生成Error> {
        if 関節list.is_empty() {
            return Err(骨格の実行用の形の生成Error::関節なし);
        }
        check関節の列(&関節list)?;
        check番号の重なりとジョイント数(&クリップlist, 関節list.len())?;
        let 骨の番号list = 関節list.iter().map(番号付きの関節::骨の番号).collect();
        let ジョイント一覧 = 関節list.iter().map(番号付きの関節::ジョイント).collect();
        Ok(Self {
            スキン: スキンデータ { ジョイント一覧 },
            骨の番号list,
            クリップlist,
        })
    }

    /// @contract 関節の木。`calcスキン行列`と`姿勢を評価する`へ渡せる。関節の添字は、`骨の番号list`の添字と同じである。
    pub fn スキン(&self) -> &スキンデータ {
        &self.スキン
    }

    pub fn 骨の番号list(&self) -> &[骨の番号] {
        &self.骨の番号list
    }

    pub fn クリップlist(&self) -> &[番号付きクリップ] {
        &self.クリップlist
    }

    pub fn findクリップ(&self, 番号: クリップの番号) -> Option<&番号付きクリップ> {
        self.クリップlist.iter().find(|クリップ| クリップ.クリップの番号() == 番号)
    }
}

fn check関節の列(関節list: &[番号付きの関節]) -> Result<(), 骨格の実行用の形の生成Error> {
    let mut 骨の番号の初出: BTreeMap<骨の番号, usize> = BTreeMap::new();
    for (関節添字, 関節) in 関節list.iter().enumerate() {
        let ジョイント = 関節.ジョイント();
        if let Some(親添字) = ジョイント.親添字()
            && 親添字 >= 関節添字
        {
            return Err(骨格の実行用の形の生成Error::親添字順序違反 { 関節添字, 親添字 });
        }
        if let Some(&先の関節添字) = 骨の番号の初出.get(&関節.骨の番号()) {
            return Err(骨格の実行用の形の生成Error::骨の番号の重なり {
                先の関節添字,
                後の関節添字: 関節添字,
                骨の番号: 関節.骨の番号(),
            });
        }
        骨の番号の初出.insert(関節.骨の番号(), 関節添字);
    }
    Ok(())
}

fn check番号の重なりとジョイント数(クリップlist: &[番号付きクリップ], 関節数: usize) -> Result<(), 骨格の実行用の形の生成Error> {
    let mut クリップの番号の初出: BTreeMap<クリップの番号, usize> = BTreeMap::new();
    for (クリップ添字, クリップ) in クリップlist.iter().enumerate() {
        if let Some(&先のクリップ添字) = クリップの番号の初出.get(&クリップ.クリップの番号()) {
            return Err(骨格の実行用の形の生成Error::クリップの番号の重なり {
                先のクリップ添字,
                後のクリップ添字: クリップ添字,
                クリップの番号: クリップ.クリップの番号(),
            });
        }
        クリップの番号の初出.insert(クリップ.クリップの番号(), クリップ添字);
        let チャンネル数 = クリップ.クリップ().ジョイントチャンネルlist().len();
        if チャンネル数 != 関節数 {
            return Err(骨格の実行用の形の生成Error::クリップのジョイント数不一致 {
                クリップ添字, チャンネル数, 関節数
            });
        }
    }
    Ok(())
}
