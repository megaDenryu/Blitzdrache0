//! 出力世界名: `POST /api/書き出し/ソースアセット`が受け取る、書き出し先ディレクトリの名前を表す値オブジェクト。
//!
//! blitz_asset_compilerの`世界のディレクトリ名`は`&'static str`しか受け付けないため
//! (コンパイル時に決まる固定の世界名を前提にした型であり、実行時にHTTPの要求本文から届く文字列を
//! 渡す口を持たない)、実行時の文字列を受け取るこの型を editor_server 側に置く。検証の観点は
//! blitz_asset_compilerの`世界のディレクトリ名`が課すもの(区切り・場所を指す文字列・使えない記号・
//! 制御文字・末尾の点や空白の禁止)と同じ意図であり、ディレクトリ名として安全な1語であることを守る。

use blitz_file::ディレクトリ名;

use super::error::書き出しエラー;

const 使えない記号: [char; 7] = [':', '*', '?', '"', '<', '>', '|'];

/// 出力世界名とは、`assets/<この名前>/`へ書き出す先のディレクトリ名のことである。
pub struct 出力世界名(String, ディレクトリ名);

impl 出力世界名 {
    /// `要求本文の世界名`が`None`または空文字なら既定の"editor_world"を使う。
    pub fn 生成する(要求本文の世界名: Option<String>) -> Result<Self, 書き出しエラー> {
        let 候補 = 要求本文の世界名.filter(|名前| !名前.is_empty()).unwrap_or_else(|| blitz_asset_compiler::対象世界::エディターの世界名().to_string());
        世界名の文字列を検証する(&候補)?;
        let ディレクトリ名 = ディレクトリ名::確かめて作る(候補.clone()).map_err(|理由| 書き出しエラー::世界名が不正(format!("{候補}: {理由}")))?;
        Ok(Self(候補, ディレクトリ名))
    }

    /// 建物1棟だけを焼いて確かめる検証の世界を指す名前。エディターの世界と別の名前にするのは、
    /// 1棟の確認のたびに書き直される使い捨てのソースが、エディターが保存した世界のソースを上書きしないためである。
    pub fn 建物一棟の検証世界を指して生成する() -> Result<Self, 書き出しエラー> {
        Self::生成する(Some(blitz_asset_compiler::対象世界::建物一棟の検証世界名().to_string()))
    }

    pub fn 文字列(&self) -> &str {
        &self.0
    }

    /// 書き出し先のディレクトリの名前。
    pub fn ディレクトリ名(&self) -> &ディレクトリ名 {
        &self.1
    }

    pub fn エディターの世界か(&self) -> bool {
        self.0 == blitz_asset_compiler::対象世界::エディターの世界名()
    }
}

fn 世界名の文字列を検証する(名前: &str) -> Result<(), 書き出しエラー> {
    if 名前.contains(['/', '\\']) {
        return Err(書き出しエラー::世界名が不正(format!("{名前}: 区切り文字を含む")));
    }
    if 名前 == "." || 名前 == ".." {
        return Err(書き出しエラー::世界名が不正(format!("{名前}: 場所を指す文字列である")));
    }
    if let Some(記号) = 名前.chars().find(|文字| 使えない記号.contains(文字)) {
        return Err(書き出しエラー::世界名が不正(format!("{名前}: 使えない記号{記号}を含む")));
    }
    if 名前.chars().any(char::is_control) {
        return Err(書き出しエラー::世界名が不正(format!("{名前:?}: 制御文字を含む")));
    }
    if 名前.ends_with('.') || 名前.ends_with(' ') {
        return Err(書き出しエラー::世界名が不正(format!("{名前:?}: 点か空白で終わる")));
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn 無指定なら既定の世界名になる() {
        assert_eq!(出力世界名::生成する(None).unwrap().文字列(), "editor_world");
    }

    #[test]
    fn 空文字も既定の世界名になる() {
        assert_eq!(出力世界名::生成する(Some(String::new())).unwrap().文字列(), "editor_world");
    }

    #[test]
    fn 通常の文字列はそのまま受理する() {
        assert_eq!(出力世界名::生成する(Some("my_world".to_string())).unwrap().文字列(), "my_world");
    }

    #[test]
    fn 区切り文字を含む文字列は拒む() {
        assert!(出力世界名::生成する(Some("a/b".to_string())).is_err());
    }

    #[test]
    fn 上の場所を指す文字列は拒む() {
        assert!(出力世界名::生成する(Some("..".to_string())).is_err());
    }
}
