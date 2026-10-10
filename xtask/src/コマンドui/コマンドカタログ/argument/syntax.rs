//! 使い方の行が見せている引数の構文。所有するのは、人が読む文字列を1つの値として保つことと、
//! その文字列の中で名指しされている引数(ハイフン2つで始まる語)を数え上げる規則である。
//!
//! 数え上げの規則をこの型の中へ置くのは、文字列の形と読み方が別々の場所で変わるのを防ぐためである。
//! 実行時の経路は文字列を使い方の行へ出すだけであり、文字列を読み直すのは引数定義との突き合わせだけである。
//! そのため数え上げと空の判定は試験の構成でだけ組み込む。

#[derive(Clone, Copy)]
pub(crate) struct 引数の構文 {
    文字列: &'static str,
}

impl 引数の構文 {
    pub(crate) const fn new(文字列: &'static str) -> Self {
        Self { 文字列 }
    }

    /// 引数を1つも解釈しないコマンドの構文は空になる。
    #[cfg(test)]
    pub(crate) fn 空か(self) -> bool {
        self.文字列.is_empty()
    }

    /// 使い方の表示に出す文字列そのもの。生の文字列へ戻すのはこの1箇所だけである。
    pub(crate) fn 文字列(self) -> &'static str {
        self.文字列
    }

    /// 構文の中で名指しされている引数の文字列を、現れた順に全部並べる。位置で意味が決まる引数は
    /// 名指しされないため、ここには現れない。
    #[cfg(test)]
    pub(crate) fn 名指しされた引数の文字列一覧(self) -> Vec<&'static str> {
        let mut 文字列一覧 = Vec::new();
        let mut 残り = self.文字列;
        while let Some(位置) = 残り.find("--") {
            let 続き = &残り[位置..];
            let 終わり = 続き.find(|文字: char| 文字 != '-' && !文字.is_ascii_alphanumeric()).unwrap_or(続き.len());
            文字列一覧.push(&続き[..終わり]);
            残り = &続き[終わり..];
        }
        文字列一覧
    }
}

#[cfg(test)]
mod tests {
    use super::引数の構文;

    #[test]
    fn 引数を取らない構文は空になる() {
        assert!(引数の構文::new("").空か());
        assert!(引数の構文::new("").名指しされた引数の文字列一覧().is_empty());
    }

    #[test]
    fn 角括弧に囲まれた名前も取り出す() {
        let 構文 = 引数の構文::new("[--large-world] [--frames <数>]");
        assert_eq!(構文.名指しされた引数の文字列一覧(), ["--large-world", "--frames"]);
    }

    #[test]
    fn 位置で渡す見出しは名指しに数えない() {
        let 構文 = 引数の構文::new("<部品名> [--out <経路>]");
        assert_eq!(構文.名指しされた引数の文字列一覧(), ["--out"]);
    }
}
