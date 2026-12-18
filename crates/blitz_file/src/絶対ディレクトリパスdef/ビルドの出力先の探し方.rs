//! @explain @contract @see @external @purpose ビルドの出力先の探し方: あるディレクトリから親へ順にたどり、cargo がビルドの出力先の直下に作る印のファイル(`CACHEDIR.TAG`)を持つ最も近いディレクトリを、cargo のビルドの出力先として返す操作。同じ印のファイルを、cargo と同じ中身で書く操作も、印の名前の正本であるこのファイルが持つ。
//! ビルドの出力先を上へたどって探す関数が呼ばれるのは、ゲームが起動引数で出力先を渡されなかったときに、実行ファイルのディレクトリから既定の出力先を導く1回だけである(`_doc/設計/パスの宣言.md`「ルートの作り方」)。
//!
//! 印のファイルで見分けるのは、出力先から実行ファイルまでの階層の数が決まらないためである。`cargo build` では実行ファイルが `<出力先>/<プロファイル>/` に、`cargo build --target <三つ組>` では `<出力先>/<三つ組>/<プロファイル>/` に置かれる。
//! 出力先の名前(`target`)で見分けないのは、`CARGO_TARGET_DIR` で出力先をどこへでも、どんな名前でも置けるためである。
//! この探し方は2026-10-09にオーナーが採用した(`_doc/設計/パスの宣言.md` の「ルートの作り方」の表)。使ってよいのはリポジトリの中で動く開発の道具とゲームの開発用の既定値だけである。配る実行ファイルのエディターでは使わない。

use super::super::ルートを作れない理由def::ルートの生成Error;
use super::絶対ディレクトリパス;

/// @external cargo がビルドの出力先の直下に作る印のファイルの名前。キャッシュのディレクトリの印の取り決め(Cache Directory Tagging Specification)が決めた名前である。
const ビルドの出力先の印のファイル名: &str = "CACHEDIR.TAG";

/// @external @purpose cargo が印のファイルへ書く中身の行。Cache Directory Tagging Specification が決めた先頭の署名の行と、cargo が足す説明の2行である。
/// 1つの文字列にせず行ごとに持つのは、改行文字を含む文字列を、conform のファイル名らしい文字列の重複の検査がファイル名と読み違えないためである。
const ビルドの出力先の印の各行: [&str; 3] = [
    "Signature: 8a477f597d28d172789f06886806bc55",
    "# This file is a cache directory tag created by cargo.",
    "# For information about cache directory tags see https://bford.info/cachedir/",
];

impl 絶対ディレクトリパス {
    /// @explain @contract @external このディレクトリの直下へ、cargo が作るのと同じ中身の印のファイルを書く。印が在れば上書きする。
    /// cargo は、出力先のディレクトリを自分で作るときにだけ印を書くため、出力先の中身を消した後に印を残したいときは呼び出し側が書き直す。
    pub fn try_writeビルドの出力先の印(&self) -> std::io::Result<()> {
        std::fs::write(self.直下のパス(ビルドの出力先の印のファイル名), format!("{}\n", ビルドの出力先の印の各行.join("\n")))
    }

    /// @explain このディレクトリ自身から親へ順にたどり、cargo のビルドの出力先の印のファイルを直下に持つ最も近いディレクトリを返す。根までたどっても無ければ失敗する。
    pub fn try_find上へたどったcargoのビルドの出力先(&self) -> Result<Self, ルートの生成Error> {
        std::iter::successors(Some(self.clone()), Self::親のディレクトリ)
            .find(|ディレクトリ| ディレクトリ.直下のパス(ビルドの出力先の印のファイル名).is_file())
            .ok_or_else(|| ルートの生成Error::ビルドの出力先が見つからない { 起点: self.to_string() })
    }
}
