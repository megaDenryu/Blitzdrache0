//! 写し先の確認: ディレクトリの中身をコピーする操作の写し先が、写し元と同じか内側にないことを、写し先を作る前に確かめる。
//!
//! 絶対ディレクトリパスは `std::path::absolute` で作られ、大文字小文字・8.3 の短い名前・長いパスの接頭辞・シンボリックリンクとジャンクションをそろえていない。そのため字の上の比べ方では同じ場所を取りこぼす。
//! 両方を `canonicalize` した正規の形で、成分ごとに比べる。写し先はまだ無くてよいので、いちばん深い既にある祖先を `canonicalize` し、残りの成分を足す。
//! 確かめるのは入口の1回でよい。入れ子の子の組は `写し元/名前` と `写し先/名前` であり、子で内側になるなら親でも内側か同じになるためである。

use std::path::{Component, PathBuf};

use super::super::コピー先を拒む理由def::コピー先の確認Error;
use super::super::絶対ディレクトリパスdef::絶対ディレクトリパス;
use super::ディレクトリの中身をコピーする操作;

impl ディレクトリの中身をコピーする操作<'_> {
    // 写し元が無いとき、祖先を調べる途中の入出力が失敗したときは、その失敗をそのまま返す。
    pub(super) fn check写し先が写し元の外にある(&self) -> std::io::Result<()> {
        let 写し元の正規の形 = self.写し元.外部の道具へ渡すパス().canonicalize()?;
        let 写し先の正規の形 = try_正規の形(self.写し先)?;
        if 写し先の正規の形 == 写し元の正規の形 {
            return Err(拒む(コピー先の確認Error::写し元と同じである { 写し元: self.写し元.to_string(), 写し先: self.写し先.to_string() }));
        }
        if 写し先の正規の形.starts_with(&写し元の正規の形) {
            return Err(拒む(コピー先の確認Error::写し元の内側にある { 写し元: self.写し元.to_string(), 写し先: self.写し先.to_string() }));
        }
        Ok(())
    }
}

fn 拒む(理由: コピー先の確認Error) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, 理由)
}

// 前提: 渡すディレクトリは絶対パスであり、根は必ず在る。いちばん深い既にある祖先の正規の形へ、まだ無い部分の成分を足す。
fn try_正規の形(ディレクトリ: &絶対ディレクトリパス) -> std::io::Result<PathBuf> {
    let パス = ディレクトリ.外部の道具へ渡すパス();
    for 祖先 in パス.ancestors() {
        match 祖先.canonicalize() {
            Ok(mut 正規の形) => {
                let 残り = パス.strip_prefix(祖先).map_err(|誤り| std::io::Error::new(std::io::ErrorKind::InvalidInput, 誤り))?;
                for 成分 in 残り.components() {
                    if matches!(成分, Component::ParentDir) {
                        return Err(拒む(コピー先の確認Error::未作成の部分が親へ出る { 写し先: ディレクトリ.to_string() }));
                    }
                    正規の形.push(成分);
                }
                return Ok(正規の形);
            }
            Err(誤り) if 誤り.kind() == std::io::ErrorKind::NotFound => {}
            Err(誤り) => return Err(誤り),
        }
    }
    Err(std::io::Error::new(std::io::ErrorKind::NotFound, format!("{ディレクトリ} の祖先に在るディレクトリが無い")))
}
