//! @purpose @explain @see レンダラーの作り方が受ける、粒子を使うかどうかの指定。「指定していない・使わない・使う」の3つを持ち、
//! 完成させるときに指定していなければ型付きのエラーで返す。`Option`の`None`では「指定していない」と「使わない」を読み分けられないため、3つの選択肢で持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断16」のC

use crate::error::生成要求不一致Error;
use crate::粒子素材def::粒子素材;

pub(super) enum 粒子の素材の指定 {
    未指定,
    使わない,
    使う(粒子素材),
}

impl 粒子の素材の指定 {
    /// @explain 使う粒子の素材を取り出す。使わない指定なら`Ok(None)`を返し、指定していなければ指定し忘れとしてエラーを返す。
    pub(super) fn try_into粒子素材(self) -> Result<Option<粒子素材>, 生成要求不一致Error> {
        match self {
            Self::未指定 => Err(生成要求不一致Error::粒子の素材を指定していない),
            Self::使わない => Ok(None),
            Self::使う(素材) => Ok(Some(素材)),
        }
    }
}
