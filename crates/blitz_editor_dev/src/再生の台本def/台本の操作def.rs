//! @contract @coupled @explain 台本の操作: 台本の1行が表す操作を、エディターへの操作・ファイルの操作・終えるの3つに分けたもの。3つは、再生の台本の進みが行を実行する時点と相手が違う(エディターへの操作は次の描画の前に照合してエディターへ渡し、ファイルの操作は行に達した描画を終えたときにその場で行い、終えるは台本を終える)。
//! 操作を足すときは、エディターへの操作なら `台本によるエディターへの操作`、ファイルの操作なら `台本によるファイルの操作` の1か所に、語と引数の対応を足す。あわせて、台本の書き方の定数と README の `--play-script` の行を書き換え、描画の前の照合で断る条件があれば照合材料にも足す。このファイルは分け方だけを持つ。

use blitz_design::{MValueObject, M不変Data};

use super::台本によるエディターへの操作def::台本によるエディターへの操作;
use super::台本によるファイルの操作def::台本によるファイルの操作;
use super::台本の行のparse_error::台本の行のparseError;

/// @explain 台本の操作とは、台本の1行が指定する、エディターへの操作か、エディターの外で行うファイルの操作か、台本を終えることのどれかのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum 台本の操作 {
    エディターへの操作(台本によるエディターへの操作),
    ファイルの操作(台本によるファイルの操作),
    終える,
}

impl M不変Data for 台本の操作 {}
impl MValueObject for 台本の操作 {}

impl 台本の操作 {
    /// @explain 行の経過秒より後ろの語(操作の語と引数)を読む。終える・ファイルの操作・エディターへの操作の順に当てはめ、どれとしても読めなければ理由を返す。
    pub(super) fn try_parse語list(語list: &[&str]) -> Result<Self, 台本の行のparseError> {
        if matches!(語list, ["終える"]) {
            return Ok(Self::終える);
        }
        if let Some(操作) = 台本によるファイルの操作::try_parse語list(語list)? {
            return Ok(Self::ファイルの操作(操作));
        }
        台本によるエディターへの操作::try_parse語list(語list).map(Self::エディターへの操作)
    }
}
