//! @purpose @contract @see @coupled 計測フォルダー: シーンビュー4つのGPU時間の計測が、ファイルを新しく作る操作で保存先に使うディレクトリ。起動の引数で受け取る。
//!
//! 計測の最初の操作はファイルを新しく作ることであり、保存先を OS 標準の画面で選ばせると人の答えを待って計測が止まる。そのため保存先は、起動する側(`cargo xtask editor-four-views-gpu-time` がコード健康診断の出力ルートの下に決める)が渡したフォルダーの中の1つにする。
//! フォルダーの中を消すのも起動する側である。エディターはリポジトリの中の場所を導かない。
//! フォルダーの中のファイルの名前はパスの木で宣言し、フォルダーの根が決まる起動の引数を読む1回だけ組み立てる(`_doc/設計/パスの宣言.md`)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{ルートの生成Error, 保存先, 絶対ディレクトリパス};

blitz_editor_core::パスの木! {
    /// @explain 計測フォルダーの中身。
    pub(crate) 計測フォルダーのパス {
        /// @explain 計測が新しく作って保存するファイル。新しく作る手順が拡張子を補った後の名前である。
        計測のファイル: ファイル = "計測.blitzchunk",
    }
}

/// @explain 計測フォルダーとは、シーンビュー4つのGPU時間の計測がファイルを新しく作るときの保存先を置くディレクトリのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 計測フォルダー {
    パス: 計測フォルダーのパス,
}

impl M不変Data for 計測フォルダー {}
impl MValueObject for 計測フォルダー {}

impl 計測フォルダー {
    pub(crate) fn ディレクトリ(&self) -> &絶対ディレクトリパス {
        self.パス.このディレクトリ()
    }

    /// @explain @contract 起動の引数の語をディレクトリとして、作業ディレクトリを基準に絶対パスへ直して包む。空の語はフォルダーにならない。
    pub(crate) fn from起動の引数(語: String) -> Result<Self, ルートの生成Error> {
        Ok(Self {
            パス: 計測フォルダーのパス::ルートから組み立てる(絶対ディレクトリパス::try_from起動引数(語)?),
        })
    }

    /// @purpose @explain 計測が新しく作って保存するファイルの保存先。拡張子を除いてあるのは、新しく作る手順が拡張子を補うためである。
    pub(crate) fn ファイルの保存先(&self) -> 保存先 {
        保存先::new(self.パス.計測のファイル().拡張子を除いたファイル())
    }
}
