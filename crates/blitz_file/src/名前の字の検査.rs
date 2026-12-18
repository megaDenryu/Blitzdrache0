//! @explain @purpose @external ディレクトリ名・ファイル名・拡張子の字を検査する純粋な検査。受け取るのは文字列、返すのは作れるかと作れない理由である。
//!
//! `const fn` にするのは、定数から作るメソッドがこの検査をコンパイル時に走らせ、破れをコンパイルの失敗として出すためである。
//! バイト単位で走査するのは、UTF-8の多バイト文字がASCIIのバイトを1つも含まないため、斜線・逆斜線・コロン・点を探すのにバイトの突き合わせで足りるからである。

#[path = "名前の字の検査/ファイルシステムが拒む名前の検査.rs"]
mod ファイルシステムが拒む名前の検査;

use super::名前を作れない理由def::名前の生成Error;

const 点: u8 = b'.';

pub(crate) const fn checkディレクトリ名(名前: &str) -> Result<(), 名前の生成Error> {
    let 区切りと点の検査 = check区切りと点(名前.as_bytes());
    if 区切りと点の検査.is_err() {
        return 区切りと点の検査;
    }
    ファイルシステムが拒む名前の検査::checkファイル名として使えるか(名前.as_bytes())
}

// @explain @contract 空・区切り文字・今の場所を指す点・親へ出うる点の連なりを拒む。ディレクトリ名とファイル名の全体が共通に通る。
const fn check区切りと点(バイト列: &[u8]) -> Result<(), 名前の生成Error> {
    if バイト列.is_empty() {
        return Err(名前の生成Error::空である);
    }
    if 区切り文字を含むか(バイト列) {
        return Err(名前の生成Error::区切り文字を含む);
    }
    if バイト列.len() == 1 && バイト列[0] == 点 {
        return Err(名前の生成Error::今の場所を指す);
    }
    if 点が連なるか(バイト列) {
        return Err(名前の生成Error::点が連なる);
    }
    Ok(())
}

/// @explain @contract 拡張子として使えるかを検査する。拡張子は点を含まず、ファイル名の後ろへ点を挟んで足されるため、ファイル名と同じ字の制限(制御文字・使えない記号・点か空白で終わる)を受ける。予約された装置の名前は検査しない。
pub(crate) const fn check拡張子(拡張子: &str) -> Result<(), 名前の生成Error> {
    let バイト列 = 拡張子.as_bytes();
    if バイト列.is_empty() {
        return Err(名前の生成Error::拡張子が空である);
    }
    if 区切り文字を含むか(バイト列) {
        return Err(名前の生成Error::区切り文字を含む);
    }
    if 指定のバイトを含むか(バイト列, 点) {
        return Err(名前の生成Error::拡張子が点を含む);
    }
    ファイルシステムが拒む名前の検査::check使用禁止文字と末尾文字(バイト列)
}

/// @explain @contract @purpose ファイル名として使えるかを検査する。拡張子の区切りの点より前を本体、後を拡張子として検査し、区切りの点が無ければ全体を本体として検査する。先頭の点だけを持つ名前(`.gitignore`)は拡張子を持たず、全体が本体である。
/// 拡張子の空を、ファイルシステムが拒む名前より先に検査するのは、`catalog.` を点で終わる名前でなく拡張子の空として告げるためである。
pub(crate) const fn checkファイル名(名前: &str) -> Result<(), 名前の生成Error> {
    let バイト列 = 名前.as_bytes();
    let 全体の検査 = check区切りと点(バイト列);
    if 全体の検査.is_err() {
        return 全体の検査;
    }
    match find拡張子の区切りの点の位置(バイト列) {
        Some(位置) if 位置 + 1 == バイト列.len() => Err(名前の生成Error::拡張子が空である),
        None | Some(_) => ファイルシステムが拒む名前の検査::checkファイル名として使えるか(バイト列),
    }
}

/// @explain `{}` が最初に現れる位置。ファイル名の雛形が鍵を入れる場所を探す。
pub(crate) const fn 鍵の位置(雛形: &str) -> Option<usize> {
    let バイト列 = 雛形.as_bytes();
    let mut 位置 = 0;
    while 位置 + 1 < バイト列.len() {
        if バイト列[位置] == b'{' && バイト列[位置 + 1] == b'}' {
            return Some(位置);
        }
        位置 += 1;
    }
    None
}

/// @explain 区切り文字(斜線・逆斜線・コロン)を含むか。雛形の前置きと後置きの検査にも使う。
pub(crate) const fn 区切り文字を含むか(バイト列: &[u8]) -> bool {
    指定のバイトを含むか(バイト列, b'/') || 指定のバイトを含むか(バイト列, b'\\') || 指定のバイトを含むか(バイト列, b':')
}

const fn 点が連なるか(バイト列: &[u8]) -> bool {
    let mut 位置 = 1;
    while 位置 < バイト列.len() {
        if バイト列[位置] == 点 && バイト列[位置 - 1] == 点 {
            return true;
        }
        位置 += 1;
    }
    false
}

/// @explain @purpose @external 拡張子の区切りの点の位置。最後の点だが、名前の先頭の点は区切りに数えない。先頭の点は、隠しファイルの印として名前の一部であるためである(標準ライブラリの `Path::extension` と同じ区切り方であり、`絶対ファイルパス` の拡張子の扱いとそろう)。
pub(crate) const fn find拡張子の区切りの点の位置(バイト列: &[u8]) -> Option<usize> {
    let mut 位置 = バイト列.len();
    while 位置 > 1 {
        位置 -= 1;
        if バイト列[位置] == 点 {
            return Some(位置);
        }
    }
    None
}

const fn 指定のバイトを含むか(バイト列: &[u8], 探すバイト: u8) -> bool {
    let mut 位置 = 0;
    while 位置 < バイト列.len() {
        if バイト列[位置] == 探すバイト {
            return true;
        }
        位置 += 1;
    }
    false
}
