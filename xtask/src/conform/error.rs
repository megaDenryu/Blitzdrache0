//! @purpose @rejected 規約検査そのものを実行できなかったことを表す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! 違反(検査が見つけた規約破り)とは別物である。違反は`違反`が表し、報告して終了コードへ写す。こちらは
//! 「検査の材料を読めなかった」「正本の宣言が消えていて突き合わせる相手がいない」という、判定に到達できなかった側である。
//! 宣言の消失を違反でなく破れとして扱うのは、消失を「一致した」と読み替えないためである。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。様式は`acceptance/error.rs`に倣う。
//!
//! どの検査が実行できなかったかを選択肢で持たないのは、どの選択肢も読もうとしたファイルと宣言を名指しており、
//! そのファイルがどの検査の材料かは台帳を見れば一意に決まるためである。検査の名前を重ねて持つと、
//! 検査を足すたびに2箇所へ書くことになる。

#[path = "error/display.rs"]
mod display;

use std::path::PathBuf;

use crate::ファイルの走査::ファイル走査Error;
use crate::型の分量::型計測Error;

#[derive(Debug)]
pub enum 規約検査Error {
    検査対象のファイルを読めなかった {
        パス: PathBuf,
        誤り: std::io::Error,
    },
    検査対象のディレクトリを読めなかった {
        ディレクトリ: PathBuf,
        誤り: std::io::Error,
    }, // 依存の白リスト検査等、ディレクトリそのものを開く検査だけが持つ破れ
    検査対象のファイルを走査できなかった(ファイル走査Error),
    リポジトリの中の表記を読めなかった {
        表記: PathBuf,
        理由: blitz_file::名前の生成Error,
    }, // 検査が名指す表記が、リポジトリのルートからの相対のファイルかディレクトリとして読めない
    型の計測を実行できなかった(型計測Error), // 型ごとの分量の経過観察だけが持つ破れ。計測の材料を読めなかった
    定数の宣言が無い {
        パス: &'static str,
        前置き: &'static str,
    }, // 突き合わせる定数の宣言が正本にも写しにも見つからない。台帳が指す宣言が消えたか改名された
    定数の文字列が閉じていない {
        パス: &'static str,
        前置き: &'static str,
    }, // 引用符で始まる定数の値に、閉じる引用符が同じ行に無い
    定数の値を数として読めない {
        パス: &'static str,
        前置き: &'static str,
        文字列: String,
        誤り: std::num::ParseFloatError,
    },
    束縛番号を読めない {
        パス: &'static str,
        前置き: &'static str,
    },
    束縛の属性が無い {
        パス: &'static str,
        変数名: &'static str,
    },
    見本の宣言が無い {
        パス: &'static str,
        宣言名: &'static str,
    },
    見本の宣言に等号が無い {
        パス: &'static str,
        宣言名: &'static str,
    },
    見本の宣言が閉じていない {
        パス: &'static str,
        宣言名: &'static str,
    },
    見本の宣言の値を数として読めない {
        パス: &'static str,
        宣言名: &'static str,
        文字列: String,
        誤り: std::num::ParseFloatError,
    },
    見本の宣言に値が1つも無い {
        パス: &'static str,
        宣言名: &'static str,
    },
    絞りの指定に値が無い {
        引数: &'static str,
    }, // `--changed-since` の次に git の参照が無い
    変えたファイルをgitから得られなかった {
        参照: String,
        理由: String,
    }, // `--changed-since` の参照から先端までの差分を git に問い合わせられなかった
}

impl std::error::Error for 規約検査Error {}

/// @explain ファイルの走査の破れを規約検査の破れへ載せる境界。走査の側は自分が規約検査の一部であることを知らない。
impl From<ファイル走査Error> for 規約検査Error {
    fn from(破れ: ファイル走査Error) -> Self {
        Self::検査対象のファイルを走査できなかった(破れ)
    }
}

/// @explain 型の計測の破れを規約検査の破れへ載せる境界。計測の側は自分が規約検査の一部であることを知らない。
impl From<型計測Error> for 規約検査Error {
    fn from(破れ: 型計測Error) -> Self {
        Self::型の計測を実行できなかった(破れ)
    }
}

impl 規約検査Error {
    /// @purpose 走査で得たパスを読めなかったときの破れ。読み取りの呼び出しが各検査に散るため、組み立てをここへ1つ置く。
    pub(crate) fn ファイルを読めなかった(パス: &std::path::Path, 誤り: std::io::Error) -> Self {
        Self::検査対象のファイルを読めなかった { パス: パス.to_path_buf(), 誤り }
    }
}
