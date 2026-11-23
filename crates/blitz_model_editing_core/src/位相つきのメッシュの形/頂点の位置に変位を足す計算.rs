//! 頂点の位置に変位を足し、全成分が有限のメッシュを返す。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): メッシュの値は `位相つきのメッシュdef.rs` が持ち、このファイルは頂点順の変位から位置を計算し、更新したメッシュか失敗の理由を返す。
use super::頂点の位置の計算errordef::頂点の位置の計算Error;
use super::{メッシュの頂点, 位相つきのメッシュ};
use blitz_design::MEntity;
use blitz_math::{ローカル, 変位};

impl 位相つきのメッシュ {
    // 頂点の列の順に対応する変位を、各頂点の位置へ足したメッシュを返す。位相と識別子と属性はそのまま引き継ぐ。前提: 変位の数が頂点の数に等しい。満たしていなければプログラムの誤りとして panic する。
    pub(crate) fn try_with変位を足した(&self, 変位list: &[変位<ローカル>]) -> Result<Self, 頂点の位置の計算Error> {
        assert!(変位list.len() == self.頂点list().len(), "変位の数が頂点の数に等しくない: 変位{}個・頂点{}個", 変位list.len(), self.頂点list().len());
        let 頂点list = self
            .頂点list()
            .iter()
            .zip(変位list)
            .map(|(頂点, 変位)| {
                let 位置 = 頂点.位置().変位を足す(*変位);
                if !位置.有限か() {
                    return Err(頂点の位置の計算Error);
                }
                Ok(メッシュの頂点::from識別子と位置(頂点.識別子().clone(), 位置))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self.with頂点を差し替えて複製した(頂点list))
    }
}
