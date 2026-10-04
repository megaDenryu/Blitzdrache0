//! surface_flow.slangのコンピュート・頂点・画素段をSPIR-Vへコンパイルする。

use std::path::Path;

use super::slangc_entry_compile::{エントリ一覧をコンパイルする, エントリ指定};
use super::slangc_locate::スラングコンパイラの所在;

const エントリ一覧: [エントリ指定; 3] = [
    エントリ指定 {
        エントリ名: "computeMain",
        ステージ: "compute",
        出力ファイル名: super::埋め込みシェーダーの宣言::粒子の表面流コンピュート,
    },
    エントリ指定 {
        エントリ名: "vertexMain",
        ステージ: "vertex",
        出力ファイル名: super::埋め込みシェーダーの宣言::粒子の表面流頂点,
    },
    エントリ指定 {
        エントリ名: "fragmentMain",
        ステージ: "fragment",
        出力ファイル名: super::埋め込みシェーダーの宣言::粒子の表面流画素段,
    },
];

pub(super) fn 三エントリをコンパイルする(slangc: &スラングコンパイラの所在, ソース絶対パス: &Path, 出力先ディレクトリ: &Path) -> Result<(), String> {
    エントリ一覧をコンパイルする(slangc, ソース絶対パス, 出力先ディレクトリ, &エントリ一覧)
}
