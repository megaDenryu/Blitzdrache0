//! @explain @contract @purpose 組むワークスペース: `cargo metadata` が答えた、組むワークスペースのルート・出力の木(`target_directory`)・試遊のビルドの宣言・全部のパッケージ。読み取った値だけを持ち、ほかの部品は `cargo metadata` の JSON を直接読まない。
//!
//! 作るときに、宣言のパッケージと実行ファイルがワークスペースに在ることまで確かめ終える。出力の木は、子の `cargo build` と同じ cargo が同じ環境で決めた場所であり、相対の `CARGO_TARGET_DIR` の解き方が食い違う心配が無い。

use blitz_file::絶対ディレクトリパス;

use super::cargoのメタデータdef::Cargoのメタデータ;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;
use super::組むワークスペースのルートdef::組むワークスペースのルート;
use super::試遊のビルドerror::試遊のビルドError;
use super::試遊のビルドの宣言def::試遊のビルドの宣言;
use super::ワークスペースのパッケージlist::ワークスペースのパッケージList;

pub(super) struct 組むワークスペース {
    ルート: 絶対ディレクトリパス,
    出力の木: 絶対ディレクトリパス,
    宣言: 試遊のビルドの宣言,
    パッケージlist: ワークスペースのパッケージList,
}

impl 組むワークスペース {
    /// @explain `cargo metadata` を1回走らせ、読み取った値から作る。宣言が誤っていれば、cargo を組む前に失敗で返す。
    pub(super) fn try_from問い合わせた結果(ルート: &組むワークスペースのルート) -> Result<Self, 試遊のビルドError> {
        let メタデータ = Cargoのメタデータ::try_問い合わせる(ルート)?;
        let 宣言 = 試遊のビルドの宣言::try_fromメタデータ(&メタデータ, &ルート.cargoの設定ファイル())?;
        let パッケージlist = ワークスペースのパッケージList::try_fromメタデータ(&メタデータ)?;
        宣言.try_確かめる(&パッケージlist, &ルート.cargoの設定ファイル())?;
        Ok(Self {
            ルート: Self::try_パスを読む(&メタデータ, "/workspace_root")?,
            出力の木: Self::try_パスを読む(&メタデータ, "/target_directory")?,
            宣言,
            パッケージlist,
        })
    }

    fn try_パスを読む(メタデータ: &Cargoのメタデータ, ポインタ: &str) -> Result<絶対ディレクトリパス, 外部の道具の呼び出しError> {
        絶対ディレクトリパス::try_from起動引数(メタデータ.try_文字列(ポインタ)?).map_err(|理由| 外部の道具の呼び出しError::出力のパスを決められなかった {
            道具: Cargoのメタデータ::道具の名前,
            理由,
        })
    }

    pub(super) fn ルート(&self) -> &絶対ディレクトリパス {
        &self.ルート
    }

    /// @explain @external cargo が成果物を置く出力の木(`target_directory`)。開発中のビルドフォルダーはこの下にある。
    pub(super) fn 出力の木(&self) -> &絶対ディレクトリパス {
        &self.出力の木
    }

    pub(super) fn 宣言(&self) -> &試遊のビルドの宣言 {
        &self.宣言
    }

    pub(super) fn パッケージlist(&self) -> &ワークスペースのパッケージList {
        &self.パッケージlist
    }
}
