//! @explain @purpose @contract @external コピー先の確認: ディレクトリの中身のコピーのコピー先が、コピー元と同じか内側にないことを、コピー先を作成する前に確認する。
//!
//! 絶対ディレクトリパスは `std::path::absolute` で作られ、大文字小文字・8.3 の短い名前・長いパスの接頭辞・シンボリックリンクとジャンクションをそろえていない。そのため字の上の比べ方では同じ場所を取りこぼす。
//! 両方を `canonicalize` した正規の形で、成分ごとに比べる。コピー先はまだ無くてよいので、実在する最も深い祖先ディレクトリを `canonicalize` し、残りのパス成分を足す。
//! 確認するのは入口の1回でよい。入れ子の子の組は `コピー元/名前` と `コピー先/名前` であり、子で内側になるなら親でも内側か同じになるためである。

use std::path::{Component, PathBuf};

use super::super::コピー先の確認error::コピー先の確認Error;
use super::super::絶対ディレクトリパスdef::絶対ディレクトリパス;
use super::ディレクトリの中身のコピー;

impl ディレクトリの中身のコピー<'_> {
    // @contract コピー元が無いとき、祖先を調べる途中の入出力が失敗したときは、その失敗をそのまま返す。
    pub(super) fn checkコピー先がコピー元の外にある(&self) -> std::io::Result<()> {
        let コピー元の正規の形 = self.コピー元.外部の道具へ渡すパス().canonicalize()?;
        let コピー先の正規の形 = self.コピー先.try_正規化する()?;
        if コピー先の正規の形 == コピー元の正規の形 {
            return Err(コピー先の確認Error::コピー元と同じである {
                コピー元: self.コピー元.to_string(),
                コピー先: self.コピー先.to_string(),
            }
            .into());
        }
        if コピー先の正規の形.starts_with(&コピー元の正規の形) {
            return Err(コピー先の確認Error::コピー元の内側にある {
                コピー元: self.コピー元.to_string(),
                コピー先: self.コピー先.to_string(),
            }
            .into());
        }
        Ok(())
    }
}

impl 絶対ディレクトリパス {
    // @explain @contract 前提: このディレクトリは絶対パスであり、根は必ず在る。実在する最も深い祖先の正規の形へ、まだ無い部分の成分を足す。
    fn try_正規化する(&self) -> std::io::Result<PathBuf> {
        let パス = self.外部の道具へ渡すパス();
        for 祖先 in パス.ancestors() {
            match 祖先.canonicalize() {
                Ok(mut 正規の形) => {
                    let 残り = パス.strip_prefix(祖先).map_err(|エラー| std::io::Error::new(std::io::ErrorKind::InvalidInput, エラー))?;
                    for 成分 in 残り.components() {
                        if matches!(成分, Component::ParentDir) {
                            return Err(コピー先の確認Error::未作成パスが親ディレクトリを指している { コピー先: self.to_string() }.into());
                        }
                        正規の形.push(成分);
                    }
                    return Ok(正規の形);
                }
                Err(エラー) if エラー.kind() == std::io::ErrorKind::NotFound => {}
                Err(エラー) => return Err(エラー),
            }
        }
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, format!("{self} の祖先ディレクトリが存在しない")))
    }
}
