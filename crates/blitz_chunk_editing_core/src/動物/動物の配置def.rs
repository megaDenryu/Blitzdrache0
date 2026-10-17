//! 動物の配置: 世界に置いた動物1匹の配置情報。識別子・動物定義の識別子・`配置情報のTransform<三次元の回転, 軸ごとの大きさ>`・画面に出す名前の組であり、位置は世界の中の大域ワールド位置で持つ。
//! 作るときに位置の成分が有限であることを確かめる。回転と大きさは型が検査を済ませている。世界の範囲の内側かは、区画割りを知るコマンドの確かめが見る。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「動物」の2。

use blitz_design::{MEntity, M不変Data, M不変Entity};
use blitz_math::大域ワールド位置;

use crate::{三次元の回転, 動物の確認Error, 動物の識別子, 動物定義の識別子, 画面に出す名前, 軸ごとの大きさ, 配置情報のTransform, 配置情報の値の生成Error};

/// 動物の配置とは、世界に置いた動物1匹の、識別子・動物定義の識別子・Transform・画面に出す名前の組のことである。位置の成分は有限である。
#[derive(Debug, Clone, PartialEq)]
pub struct 動物の配置 {
    識別子: 動物の識別子,
    定義: 動物定義の識別子,
    transform: 配置情報のTransform<三次元の回転, 軸ごとの大きさ>,
    名前: 画面に出す名前,
}

impl M不変Data for 動物の配置 {}
impl M不変Entity for 動物の配置 {}

impl 動物の配置 {
    /// Transformの位置の成分が有限であることを確かめて作る。
    pub fn try_new(識別子: 動物の識別子, 定義: 動物定義の識別子, transform: 配置情報のTransform<三次元の回転, 軸ごとの大きさ>, 名前: 画面に出す名前) -> Result<Self, 動物の確認Error> {
        if !位置が有限か(transform.位置()) {
            return Err(配置情報の値の生成Error::位置が有限でない.into());
        }
        Ok(Self { 識別子, 定義, transform, 名前 })
    }

    /// 動物定義の識別子。
    pub fn 定義(&self) -> 動物定義の識別子 {
        self.定義
    }

    // Transformを置き換えた配置。前提: Transformの位置の成分は有限である(コマンドの確かめが確かめる)。
    pub(crate) fn with_transform(self, transform: 配置情報のTransform<三次元の回転, 軸ごとの大きさ>) -> Self {
        assert!(位置が有限か(transform.位置()), "動物の配置へ置き換えるTransformの位置が有限であるという前提が破られた");
        Self { transform, ..self }
    }

    // 画面に出す名前を置き換えた配置。
    pub(crate) fn with名前(self, 名前: 画面に出す名前) -> Self {
        Self { 名前, ..self }
    }
}

// 大域ワールド位置の成分がどれも有限か。
pub(crate) fn 位置が有限か(位置: 大域ワールド位置) -> bool {
    [位置.x(), 位置.y(), 位置.z()].iter().all(|成分| 成分.値().is_finite())
}

impl MEntity for 動物の配置 {
    type 識別子 = 動物の識別子;

    fn 識別子(&self) -> &動物の識別子 {
        &self.識別子
    }
}

impl crate::配置情報::配置情報 for 動物の配置 {
    type 定義の識別子 = 動物定義の識別子;
    type 回転 = 三次元の回転;
    type 大きさ = 軸ごとの大きさ;

    fn 定義の識別子(&self) -> 動物定義の識別子 {
        self.定義
    }

    fn 定義の表示名(&self) -> &str {
        self.定義.表示名()
    }

    fn transform(&self) -> 配置情報のTransform<三次元の回転, 軸ごとの大きさ> {
        self.transform
    }

    fn 画面に出す名前(&self) -> &画面に出す名前 {
        &self.名前
    }
}
