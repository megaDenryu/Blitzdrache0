//! @external @see @explain @contract Bruneton 2017実装のCPU参照から、大気の物理量の期待値を焼く工程。
//! 受け取るのは`precomputed_atmospheric_scattering`の作業コピーのパス、書き出すのは
//! `crates/blitz_render/data/bruneton_reference.txt`である。
//!
//! 出典: Eric Bruneton, "Precomputed Atmospheric Scattering: a New Implementation" (2017)の公開実装
//! (https://github.com/ebruneton/precomputed_atmospheric_scattering、3条項BSDライセンス)。
//! 焼き出しの対象として固定したリビジョンは`revision.rs`が定数で持ち、作業コピーの実測値と一致しなければ生成を拒む。
//! 作業コピーの追跡下のファイルに未コミットの変更があるときも、焼いたコードと出自の表示が食い違うため同様に拒む。
//! 参照実装のコードそのものはこのリポジトリへ取り込まず、その出力である数値だけを焼く。
//!
//! 手順(いずれもリポジトリルートで実行する):
//!   git clone https://github.com/ebruneton/precomputed_atmospheric_scattering <作業パス>
//!   git -C <作業パス> submodule update --init external/dimensional_types
//!   cargo xtask gen-atmosphere-reference <作業パス>
//!
//! 参照実装はGLSLをC++として取り込む構成であり、構築にはMSVCのC++ツールセットが要る。
//! 構築手順は`xtask/reference/build_bruneton_dump.bat`が持ち、そこからvswhere経由でvcvarsを呼ぶ。
//! この経路はWindows専用である。参照が焼けない環境では、大気数学の検証は解析的な閉形式との一致で行う。

#[path = "大気の参照の生成/build.rs"]
mod build;
#[path = "大気の参照の生成/emit.rs"]
mod emit;
#[path = "大気の参照の生成/error.rs"]
mod error;
#[path = "大気の参照の生成/revision.rs"]
mod revision;

use std::process::ExitCode;

use blitz_file::絶対ディレクトリパス;

use error::大気の期待値の焼き出しError;

blitz_file::パスの木! {
    /// @explain 大気の参照実装(`precomputed_atmospheric_scattering`)の作業コピーの中で、焼き出しが読むもの。
    参照実装の作業コピーのパス {
        /// @explain 大気の数学。
        大気: ディレクトリ(参照実装の大気のパス) = "atmosphere" {
            /// @explain GLSL の関数。
            関数: ファイル = "functions.glsl",
            /// @explain 参照の C++ の実装。
            参照: ディレクトリ(参照実装の参照のパス) = "reference" {
                /// @explain GLSL を C++ として取り込む関数。
                関数: ファイル = "functions.cc",
            },
        },
        /// @explain 外部の部分モジュール。
        外部: ディレクトリ(参照実装の外部のパス) = "external" {
            /// @explain 単位付き数値ライブラリの部分モジュール。
            単位付き数値: ディレクトリ(単位付き数値の部分モジュールのパス) = "dimensional_types" {
                数学: ディレクトリ(単位付き数値の数学のパス) = "math" {
                    スカラー: ファイル = "scalar.h",
                },
            },
        },
    }
}

pub fn 大気の期待値を生成する(引数一覧: &[String]) -> ExitCode {
    let Some(参照パス) = 引数一覧.first() else {
        eprintln!("[xtask] gen-atmosphere-reference失敗: precomputed_atmospheric_scatteringの作業コピーのパスを引数に渡すこと");
        return ExitCode::FAILURE;
    };
    let 作業コピー = match 絶対ディレクトリパス::try_from起動引数(参照パス.as_str()) {
        Ok(ディレクトリ) => 参照実装の作業コピーのパス::ルートから組み立てる(ディレクトリ),
        Err(理由) => {
            eprintln!("[xtask] gen-atmosphere-reference失敗: 作業コピーのパス{参照パス}を絶対パスにできない: {理由}");
            return ExitCode::FAILURE;
        }
    };
    match try_焼く(&作業コピー) {
        Ok(要約) => {
            println!("[xtask] gen-atmosphere-reference成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] gen-atmosphere-reference失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_焼く(作業コピー: &参照実装の作業コピーのパス) -> Result<String, 大気の期待値の焼き出しError> {
    let リビジョン = revision::check焼き出しの出自(作業コピー)?;
    let 実行ファイル = build::try_焼き出しを構築する(作業コピー)?;
    let 本文 = build::try_焼き出しを実行する(&実行ファイル)?;
    emit::try_write大気の期待値(&本文, &リビジョン)
}
