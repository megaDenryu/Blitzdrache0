//! 編集ファイルを保存するファイルの場所と、そこへの入出力の失敗。ファイルシステムへ触るのはこの型のメソッドだけであり、書き込みは一時ファイル経由の書き込みを通す。
//! ファイルを新しい置き場へ初めて保存するとき置き場のディレクトリがまだ無いため、親のディレクトリを作る書き込みを使う。
//! 保存先が持つのはパスの基盤の絶対ファイルパスであり、ダイアログで選ばれたファイルか、宣言したファイルから作る(`_doc/設計/パスの宣言.md`)。

use blitz_design::{MValueObject, M不変Data};
use blitz_file::{ルートの生成Error, 絶対ファイルパス};

use crate::{ファイルの拡張子, 保存の内容, 入出力の向き};

/// 保存先とは、開いている編集ファイルを書き込み、読み直すファイルの場所のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 保存先 {
    ファイル: 絶対ファイルパス,
}

impl M不変Data for 保存先 {}
impl MValueObject for 保存先 {}

impl 保存先 {
    /// 絶対ファイルパスを保存先として包む。
    pub fn new(ファイル: 絶対ファイルパス) -> Self {
        Self { ファイル }
    }

    /// OS標準のダイアログで選ばれたファイルを保存先にする。ファイルが決まるのはこの1回であり、作業ディレクトリへの依存もここで閉じる。
    pub fn try_fromダイアログで選ばれたもの(選ばれたもの: std::path::PathBuf) -> Result<Self, ルートの生成Error> {
        Ok(Self::new(絶対ファイルパス::try_fromダイアログで選ばれたもの(選ばれたもの)?))
    }

    /// 保存の内容を一時ファイル経由の書き込みで保存先へ書く。書き込みの途中で失敗しても、保存先の前の内容は残る。
    pub fn try_書き込む(&self, 内容: &保存の内容) -> Result<(), 保存先の入出力Error> {
        self.ファイル
            .try_親のディレクトリを作って一時ファイル経由で書き込む(内容.バイト列())
            .map_err(|誤り| 保存先の入出力Error::new(入出力の向き::書き込み, self.clone(), &誤り))
    }

    /// 保存先のファイルを読んで保存の内容にする。
    pub fn try_読む(&self) -> Result<保存の内容, 保存先の入出力Error> {
        self.ファイル.try_読む().map(保存の内容::new).map_err(|誤り| 保存先の入出力Error::new(入出力の向き::読み込み, self.clone(), &誤り))
    }

    /// 保存先のファイル。
    pub fn ファイル(&self) -> &絶対ファイルパス {
        &self.ファイル
    }

    /// 人へ見せるためのパスの表記。失敗の文がこのメソッドを通る。
    pub fn 表示用の表記(&self) -> &絶対ファイルパス {
        &self.ファイル
    }

    /// 人へ見せるための、ディレクトリを除いたファイルの名前の表記。ウィンドウの題名がファイル名としてこのメソッドを通る。
    pub fn ファイルの名前の表記(&self) -> String {
        self.ファイル.名前の表記()
    }

    /// ファイルの名前が、点と拡張子で終わっているか。
    pub fn 拡張子で終わるか(&self, 拡張子: &ファイルの拡張子) -> bool {
        self.ファイル.拡張子を持つか(拡張子.パスの基盤の拡張子())
    }

    /// ファイルの名前が拡張子で終わっていなければ、点と拡張子を後ろへ足した保存先を返す。別の拡張子が付いていても置き換えず、後ろへ足す。
    #[must_use]
    pub fn 拡張子を補った保存先(self, 拡張子: &ファイルの拡張子) -> Self {
        if self.拡張子で終わるか(拡張子) {
            return self;
        }
        Self::new(self.ファイル.拡張子を足したファイル(拡張子.パスの基盤の拡張子()))
    }
}

/// 保存先の入出力の失敗とは、保存先へ書き込めなかったか、保存先を読めなかったことの理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("保存先 {} {向き}: {説明}", .保存先.表示用の表記())]
pub struct 保存先の入出力Error {
    向き: 入出力の向き,
    保存先: 保存先,
    種類: std::io::ErrorKind,
    説明: String,
}

impl M不変Data for 保存先の入出力Error {}
impl MValueObject for 保存先の入出力Error {}

impl 保存先の入出力Error {
    fn new(向き: 入出力の向き, 保存先: 保存先, 誤り: &std::io::Error) -> Self {
        Self {
            向き,
            保存先,
            種類: 誤り.kind(),
            説明: 誤り.to_string(),
        }
    }

    /// 失敗したのが書き込みか読み込みか。
    pub fn 向き(&self) -> 入出力の向き {
        self.向き
    }

    /// 失敗した保存先。
    pub fn 保存先(&self) -> &保存先 {
        &self.保存先
    }

    /// OSが返した入出力の失敗の種類。
    pub fn 種類(&self) -> std::io::ErrorKind {
        self.種類
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use blitz_file::絶対ファイルパス;

    use super::保存先;
    use crate::ファイルの拡張子;

    fn 名前の保存先(名前: &str) -> 保存先 {
        保存先::new(絶対ファイルパス::try_from起動引数(名前).unwrap())
    }

    #[test]
    fn 拡張子の無い名前には拡張子を足し同じ拡張子の名前はそのままにし別の拡張子の名前には後ろへ足す() {
        let 試験の拡張子 = ファイルの拡張子::new("blitzchunk");
        let 補う = |名前: &str| 名前の保存先(名前).拡張子を補った保存先(&試験の拡張子).ファイルの名前の表記();
        assert_eq!(補う("丘"), "丘.blitzchunk");
        assert_eq!(補う("丘.blitzchunk"), "丘.blitzchunk");
        assert_eq!(補う("丘.txt"), "丘.txt.blitzchunk");
    }

    #[test]
    fn 拡張子で終わるかは最後の拡張子だけを比べる() {
        let 試験の拡張子 = ファイルの拡張子::new("blitzchunk");
        let 終わるか = |名前: &str| 名前の保存先(名前).拡張子で終わるか(&試験の拡張子);
        assert!(終わるか("丘.blitzchunk"));
        assert!(終わるか("丘.txt.blitzchunk"));
        assert!(!終わるか("丘"));
        assert!(!終わるか("丘.blitzchunk.txt"));
        assert!(!終わるか("丘blitzchunk"));
    }
}
