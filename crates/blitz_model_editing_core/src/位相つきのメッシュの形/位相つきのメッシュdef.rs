//! 位相つきのメッシュ本体。頂点と面と、面から決まる辺と、属性を持つ。
//! 変位を足す計算と頂点の差し替えを同じ場所に置くと、面・辺・属性を保つ複製メソッドを私有にできる。
//! 面と辺と属性は `Arc` で持ち、頂点の位置だけを変えたメッシュ(シェイプキー・頂点の移動・鏡の層を位置だけ計算し直した結果)は、入力と同じ面と辺と属性を共有する。ドラッグのあいだ毎フレーム作るメッシュで、面ごとの角の列を複製しないためである。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_design::{MEntity, M共有される不変Data};
use blitz_math::{ローカル, 位置, 変位};

use super::面の角から辺の計算::calc面の角から辺list;
use super::頂点の位置の計算errordef::頂点の位置の計算Error;
use super::{メッシュの辺, メッシュの辺List, メッシュの面, メッシュの面List, メッシュの頂点, 属性Map, 辺の番号, 面の番号, 頂点の番号};
use crate::属性::選択の属性;
use crate::{属性の値List, 属性の鍵};

/// 位相つきのメッシュとは、識別子と位置を持つ頂点の列と、識別子と角の列を持つ面の列と、面の角から決まる辺の列と、要素ごとの値の列である属性を持つメッシュのことである。
/// 大きい値であり、層ごとの計算では複製せずに `Arc` で共有して参照するため、`M共有される不変Data` を実装し、`Clone` を持たない。位置の型が `Eq` を持たないので、`PartialEq` だけを持つ。面と辺と属性は、位置だけが違うメッシュどうしで `Arc` を共有する。
/// 属性は(名前・領域)を鍵にして属性Mapが持ち、値の列の長さは領域の要素の数に等しく、値の種類は鍵の名前と領域に合う。
#[derive(Debug, PartialEq)]
pub struct 位相つきのメッシュ {
    頂点list: Vec<メッシュの頂点>,
    面list: Arc<メッシュの面List>,
    辺list: Arc<メッシュの辺List>,
    属性: Arc<属性Map>,
}

impl M共有される不変Data for 位相つきのメッシュ {}

impl 位相つきのメッシュ {
    /// 確認済みの頂点と面から辺を計算し、属性を持たないメッシュを作る。メッシュの組み立て器だけが使う。辺は、面と角をそれぞれ先頭から順に見て、初めて現れた順に並べる。
    pub(super) fn from確認済みの頂点と面(頂点list: Vec<メッシュの頂点>, 面list: Vec<メッシュの面>) -> Self {
        let 辺list = calc面の角から辺list(&面list);
        Self {
            頂点list,
            面list: Arc::new(メッシュの面List::from面list(面list)),
            辺list: Arc::new(メッシュの辺List::from辺list(辺list)),
            属性: Arc::default(),
        }
    }

    /// 属性Mapを持たせたメッシュを返す。操作の組み立て器だけが使い、入力の属性を要素の引き継ぎに沿って流した値の列を渡す。
    /// 前提: 属性の値Listの長さが、鍵の領域の要素の数に等しく、値の種類が鍵の名前と領域に合う。満たしていなければプログラムの誤りとして panic する。
    #[must_use]
    pub(super) fn with属性map(self, 属性map: BTreeMap<属性の鍵, 属性の値List>) -> Self {
        for (鍵, 値) in &属性map {
            assert!(値.長さ() == self.calc要素の数(鍵.領域()), "属性の値の列の長さは、領域の要素の数に等しい不変条件が破れている: {鍵:?}");
            assert!(値.鍵に合う種類か(鍵), "属性の値の列の種類は、鍵の名前と領域に合う不変条件が破れている: {鍵:?}");
        }
        Self {
            属性: Arc::new(属性Map::from鍵と値listのmap(属性map)),
            ..self
        }
    }

    /// 頂点の列を返す。配列の添字が、このメッシュの中の頂点の番号である。
    pub fn 頂点list(&self) -> &[メッシュの頂点] {
        &self.頂点list
    }

    /// 面の列を返す。配列の添字が、このメッシュの中の面の番号である。
    pub fn 面list(&self) -> &[メッシュの面] {
        self.面list.面list()
    }

    /// 辺の列を返す。面の角から決まり、同じ辺は初めて現れた1回だけを残して作るので、重複しない。配列の添字が、このメッシュの中の辺の番号である。
    pub fn 辺list(&self) -> &[メッシュの辺] {
        self.辺list.辺list()
    }

    /// 指定した番号の頂点を返す。前提: 番号がこのメッシュの頂点の列の範囲内にある(このメッシュの面の角か、`iter頂点の番号と頂点` から得た番号であれば満たす)。
    pub fn 頂点(&self, 番号: 頂点の番号) -> &メッシュの頂点 {
        &self.頂点list[番号.添字()]
    }

    /// 指定した番号の面を返す。前提: 番号がこのメッシュの面の列の範囲内にある(`iter面の番号と面` から得た番号であれば満たす)。
    pub fn 面(&self, 番号: 面の番号) -> &メッシュの面 {
        &self.面list()[番号.添字()]
    }

    /// 指定した番号の辺を返す。前提: 番号がこのメッシュの辺の列の範囲内にある(`iter辺の番号と辺` から得た番号であれば満たす)。
    pub fn 辺(&self, 番号: 辺の番号) -> &メッシュの辺 {
        &self.辺list()[番号.添字()]
    }

    /// 属性Mapへの参照を返す。属性の値の列・鍵の順の全一覧・選択は、返した属性Mapから読む。
    pub fn 属性map(&self) -> &属性Map {
        &self.属性
    }

    // 頂点を複製し、面と辺と属性の `Arc` を共有した、同じ内容のメッシュを返す。頂点の列の複製なので、入力をそのまま渡せるときは `Arc` を共有して使い、これは使わない。入力から作り変えるときは、この複製を1回だけ行い、続けて `with属性を置いた` などで作り変える。
    #[must_use]
    pub(crate) fn 複製する(&self) -> Self {
        self.with頂点を差し替えて複製した(self.頂点list.clone())
    }

    // 属性を1つ置いた(同じ鍵があれば置き換えた)メッシュを返す。前提: 値の列の長さが、鍵の領域の要素の数に等しく、値の種類が鍵の名前と領域に合う。満たしていなければプログラムの誤りとして panic する。
    #[must_use]
    pub(crate) fn with属性を置いた(self, 鍵: 属性の鍵, 値: 属性の値List) -> Self {
        assert!(値.長さ() == self.calc要素の数(鍵.領域()), "属性の値の列の長さは、領域の要素の数に等しい不変条件が破れている: {鍵:?}");
        assert!(値.鍵に合う種類か(&鍵), "属性の値の列の種類は、鍵の名前と領域に合う不変条件が破れている: {鍵:?}");
        Self {
            属性: Arc::new(self.属性.with置いた(鍵, 値)),
            ..self
        }
    }

    // 選択の属性を、新しい選択へ置き直したメッシュを返す。今の選択の属性は全部の領域から外し、新しい選択があれば、その領域だけに置く。前提: 新しい選択の値の列の長さが、領域の要素の数に等しい。満たしていなければプログラムの誤りとして panic する。
    #[must_use]
    pub(crate) fn with選択を置き直した(self, 新しい選択: Option<選択の属性>) -> Self {
        let 外した = Self {
            属性: Arc::new(self.属性.with選択を外した()),
            ..self
        };
        match 新しい選択 {
            Some(選択) => 外した.with属性を置いた(選択.to鍵(), 選択.into値list()),
            None => 外した,
        }
    }

    // 頂点の列の順に対応する変位を、各頂点の位置へ足したメッシュを返す。位相と識別子と属性はそのまま引き継ぐ。前提: 変位の数が頂点の数に等しい。満たしていなければプログラムの誤りとして panic する。
    pub(crate) fn try_with変位を足した(&self, 変位list: &[変位<ローカル>]) -> Result<Self, 頂点の位置の計算Error> {
        assert!(変位list.len() == self.頂点list().len(), "変位の数が頂点の数に等しくない: 変位{}個・頂点{}個", 変位list.len(), self.頂点list().len());
        let 頂点list = self
            .頂点list()
            .iter()
            .zip(変位list)
            .map(|(頂点, 変位)| {
                let 位置 = 頂点.位置().変位を足す(*変位);
                if !位置.有限か() {
                    return Err(頂点の位置の計算Error);
                }
                Ok(メッシュの頂点::from識別子と位置(頂点.識別子().clone(), 位置))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self.with頂点を差し替えて複製した(頂点list))
    }

    // 頂点の識別子と面と辺と属性をそのまま引き継ぎ、頂点の位置だけを、頂点の列の順に並べた位置へ置き換えたメッシュを返す。前提: 位置の数が頂点の数に等しい。満たしていなければプログラムの誤りとして panic する。
    #[must_use]
    pub(crate) fn with位置を置き換えた(&self, 位置list: impl IntoIterator<Item = 位置<ローカル>>) -> Self {
        let mut 位置iter = 位置list.into_iter();
        let 頂点list: Vec<メッシュの頂点> = self.頂点list.iter().zip(位置iter.by_ref()).map(|(頂点, 位置)| メッシュの頂点::from識別子と位置(頂点.識別子().clone(), 位置)).collect();
        assert!(頂点list.len() == self.頂点list.len() && 位置iter.next().is_none(), "位置の数が頂点の数({}個)と違う", self.頂点list.len());
        self.with頂点を差し替えて複製した(頂点list)
    }

    // 頂点の識別子と面と辺と属性が、他のメッシュと同じか。頂点の位置は比べない。層の結果の位置だけを計算し直せるかを決めるために使う。面と辺と属性は、同じ `Arc` なら中身を比べない。
    pub(crate) fn 位置のほかが同じか(&self, 他: &Self) -> bool {
        self.頂点list.len() == 他.頂点list.len()
            && self.頂点list.iter().zip(&他.頂点list).all(|(頂点, 他の頂点)| 頂点.識別子() == 他の頂点.識別子())
            && (Arc::ptr_eq(&self.面list, &他.面list) || self.面list == 他.面list)
            && (Arc::ptr_eq(&self.辺list, &他.辺list) || self.辺list == 他.辺list)
            && (Arc::ptr_eq(&self.属性, &他.属性) || self.属性 == 他.属性)
    }

    // 頂点の列を差し替え、面と辺と属性の `Arc` を共有したメッシュを返す。
    fn with頂点を差し替えて複製した(&self, 頂点list: Vec<メッシュの頂点>) -> Self {
        Self {
            頂点list,
            面list: Arc::clone(&self.面list),
            辺list: Arc::clone(&self.辺list),
            属性: Arc::clone(&self.属性),
        }
    }
}
