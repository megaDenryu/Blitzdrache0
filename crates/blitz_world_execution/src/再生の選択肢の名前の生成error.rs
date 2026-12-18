//! @contract 保存した文字列から作る場合も、空の名前を境目へ渡さない。

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 再生の選択肢の名前の生成Error {
    #[error("再生の選択肢の名前は空にできない")]
    空の名前,
}

impl blitz_design::M不変Data for 再生の選択肢の名前の生成Error {}
