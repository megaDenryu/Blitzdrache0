//! @explain @contract @see 人物の名簿と台本の組の、カタログからの読み込み。担当する工程は、カタログを受け取り、安定ID `world_people` と `world_script` の2つの生成物を読んで、組か型付きの失敗を返すことである。
//! 2つが同じベイクの世代であるか(人物の集合が等しいか)を、読む入口のこの1か所で検査する。
//! 参照: `_doc/設計/人物定義.md`

use blitz_engine::カタログ;

use crate::{人物の名簿と台本, 人物の名簿と台本のreadError, 台本, 置いた人物の名簿};

impl 人物の名簿と台本 {
    /// @explain @contract カタログの `world_people` と `world_script` を読む。どちらも載っていなければ人物のいない組を返す。
    /// 片方だけが載っているか、名簿と台本で人物の集合が違えば、壊れた生成物として型付きの失敗を返す。
    pub fn try_カタログから読む(カタログ: &カタログ) -> Result<Self, 人物の名簿と台本のreadError> {
        let 名簿 = 置いた人物の名簿::try_カタログから読む(カタログ).map_err(人物の名簿と台本のreadError::名簿を読めない)?;
        let 台本 = 台本::try_カタログから読む(カタログ).map_err(人物の名簿と台本のreadError::台本を読めない)?;
        match (名簿.人物list().is_empty(), 台本) {
            (true, None) => Ok(Self::人物のいない組()),
            (false, None) => Err(人物の名簿と台本のreadError::名簿だけが載っている),
            (true, Some(_)) => Err(人物の名簿と台本のreadError::台本だけが載っている),
            (false, Some(台本)) => Ok(Self::try_new(名簿, 台本)?),
        }
    }
}
