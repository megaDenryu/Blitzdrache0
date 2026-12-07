//! 共有される配置情報の一覧の行List: 世界の配置情報の一覧の行のListを、複製せず `Arc` で共有して読むために包む値。
//! 一覧のパネルの部品と、それを持つチャンク編集のパネルは、描画ごとに値として作り直される。そのたびに行のListを写さないよう、行のListは1つの実体を `Arc` で共有する。
//! `配置情報の一覧の行List` は `配置情報の種類の一覧!` が生成する `M不変Data` の型であり、`M不変Data` と `M共有される不変Data` は同時に名乗れないため、共有する側はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。

use blitz_design::M共有される不変Data;

use super::配置情報の一覧の行List;

/// 共有される配置情報の一覧の行Listとは、世界の配置情報の一覧の行のListを、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq)]
pub struct 共有される配置情報の一覧の行List {
    行list: 配置情報の一覧の行List,
}

impl M共有される不変Data for 共有される配置情報の一覧の行List {}

impl 共有される配置情報の一覧の行List {
    /// 行のListを包む。
    pub fn new(行list: 配置情報の一覧の行List) -> Self {
        Self { 行list }
    }

    /// 包んだ行のList。
    pub fn 行list(&self) -> &配置情報の一覧の行List {
        &self.行list
    }
}
