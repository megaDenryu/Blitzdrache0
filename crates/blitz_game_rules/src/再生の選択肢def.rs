//! @purpose ゲームの選択と世界実行の具体化をゲームのクレートへ閉じる。

use blitz_world_execution::ホストが使う名前::{
    ゲーム操作の適用の方式, 世界実行, 世界実行の入口, 再生の選択肢List, 再生の選択肢の名前, 再生の選択肢の検索Error, 再生の選択肢の項目, 動く個体の描画先
};

use crate::歩くだけ;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 再生の選択肢 {
    /// @explain 移動と接地だけを回すゲーム。
    歩くだけ,
}

impl 再生の選択肢 {
    /// @explain ゲームの選択肢を、DLLの中を指さない所有する一覧へコピーする。
    pub fn calc再生の選択肢list() -> 再生の選択肢List {
        let 項目list = Self::全部の選択肢().iter().copied().map(Self::into再生の選択肢の項目).collect();
        match 再生の選択肢List::try_from項目list(項目list) {
            Ok(選択肢list) => 選択肢list,
            Err(エラー) => panic!("ゲームが列挙する再生の選択肢は1つ以上で名前が重ならない: {エラー}"),
        }
    }

    /// @explain @contract ホストと共有する再生の選択肢の名前を、一覧と同じ列挙から探す。過去のDLLで選んだ未知の名前は拒む。
    pub fn try_from再生の選択肢の名前(選んだ名前: &再生の選択肢の名前) -> Result<Self, 再生の選択肢の検索Error> {
        Self::全部の選択肢()
            .iter()
            .copied()
            .find(|選択肢| 選択肢.into再生の選択肢の項目().名前() == 選んだ名前)
            .ok_or_else(|| 再生の選択肢の検索Error::一覧に無い名前 { 名前: 選んだ名前.名前().to_owned() })
    }

    pub fn into世界実行(self, 操作の適用の方式: ゲーム操作の適用の方式, プレイヤーの描画先: 動く個体の描画先) -> Box<dyn 世界実行の入口> {
        match self {
            Self::歩くだけ => Box::new(世界実行::fromゲーム(歩くだけ::new(), 操作の適用の方式, プレイヤーの描画先)),
        }
    }
}

// @coupled @purpose 列挙と項目の変換を同じ宣言から作るため、変種の追加時にはこの宣言も更新しなければmatchが網羅しない。
macro_rules! 再生の選択肢の列挙 {
    ($($変種:ident => { 名前: $名前:expr, 説明: $説明:expr }),+ $(,)?) => {
        impl 再生の選択肢 {
            /// @explain 全部の選択肢。項目への変換と同じ宣言を使う。
            pub fn 全部の選択肢() -> &'static [Self] {
                &[$(Self::$変種),+]
            }

            fn into再生の選択肢の項目(self) -> 再生の選択肢の項目 {
                match self {
                    $(Self::$変種 => {
                        let 名前 = 再生の選択肢の名前::try_new(($名前).to_owned())
                            .unwrap_or_else(|エラー| panic!("ゲームが定義した再生の選択肢の名前は空でない: {エラー}"));
                        再生の選択肢の項目::from名前と説明(名前, ($説明).to_owned())
                    }),+
                }
            }
        }
    };
}

再生の選択肢の列挙! {
    歩くだけ => {
        名前: "歩くだけ",
        説明: "キツネの移動と接地とカメラ追従だけを回す、いちばん小さな見本のゲームです。"
    },
}
