//! @explain @external @purpose 基準の下の成分: 基準のパスの下にある対象のパスから、基準を取り除いた残りの成分を求める計算。2つのパスの表記が同じかでなく、指す場所が同じかで、対象が基準の下にあるかを決める。
//!
//! Windows では、ドライブ名と名前の大文字と小文字の違いと、長いパスの接頭辞(`\?\`)の有無の違いを、同じ場所として扱う。NTFS が名前を大文字へそろえて比べることと、同じドライブを `C:` と `\?\C:` の2つの接頭辞で書けることのためである。基準が `C:\Proj`、対象が `c:\proj\a.txt` なら、対象は基準の下にある。
//! ファイルシステムは読まない。リンクを解いた実体が同じ場所かは、この計算でなく、実体を正規化できる呼び手が確認する。

use std::ffi::OsStr;
use std::path::{Component, Path, Prefix};

// @explain 基準の成分を、対象の先頭から同じ場所を指す成分として1つずつ取り除いた残りの成分。基準より成分が少ないか、同じ場所を指さない成分があれば、基準の下に無いとして無い。
pub(crate) fn find残りの成分<'対象>(基準: &Path, 対象: &'対象 Path) -> Option<Vec<Component<'対象>>> {
    let mut 対象の成分 = 対象.components();
    for 基準の成分 in 基準.components() {
        if !同じ場所を指す成分か(基準の成分, 対象の成分.next()?) {
            return None;
        }
    }
    Some(対象の成分.collect())
}

fn 同じ場所を指す成分か(一方: Component<'_>, 他方: Component<'_>) -> bool {
    match (一方, 他方) {
        (Component::Prefix(一方の接頭辞), Component::Prefix(他方の接頭辞)) => 比べるための接頭辞(一方の接頭辞.kind()) == 比べるための接頭辞(他方の接頭辞.kind()),
        (Component::Normal(一方の名前), Component::Normal(他方の名前)) => 同じ名前か(一方の名前, 他方の名前),
        (一方, 他方) => 一方 == 他方,
    }
}

// @explain 長いパスの接頭辞を、同じ場所を指す普通の接頭辞へ直し、ドライブ名を大文字へそろえる。
fn 比べるための接頭辞(接頭辞: Prefix<'_>) -> Prefix<'_> {
    match 接頭辞 {
        Prefix::Disk(ドライブ) | Prefix::VerbatimDisk(ドライブ) => Prefix::Disk(ドライブ.to_ascii_uppercase()),
        Prefix::VerbatimUNC(サーバー, 共有) => Prefix::UNC(サーバー, 共有),
        他の接頭辞 => 他の接頭辞,
    }
}

// @external @explain NTFS は名前を大文字へそろえる表で比べるため、Windows では大文字へそろえて比べる。UTF-8 で表せない名前は、そのまま比べる。
#[cfg(windows)]
fn 同じ名前か(一方: &OsStr, 他方: &OsStr) -> bool {
    match (一方.to_str(), 他方.to_str()) {
        (Some(一方の文字列), Some(他方の文字列)) => 一方の文字列.chars().flat_map(char::to_uppercase).eq(他方の文字列.chars().flat_map(char::to_uppercase)),
        _ => 一方 == 他方,
    }
}

#[cfg(not(windows))]
fn 同じ名前か(一方: &OsStr, 他方: &OsStr) -> bool {
    一方 == 他方
}
