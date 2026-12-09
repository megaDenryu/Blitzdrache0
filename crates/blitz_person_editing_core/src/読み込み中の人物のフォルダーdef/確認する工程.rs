//! 確認する工程: 読み終えたフォルダーから、識別子の重なりと配置の参照先の問題を見つけ、問題が無ければ読んだ人物のフォルダーにする。
//!
//! 呼び出し元は中身を知らずに呼べる。受け取るのは読み込み中のフォルダーで、返すのは確認し終えたフォルダーか、問題を全部並べた失敗である。

use std::collections::BTreeMap;

use super::読み込み中の人物のフォルダー;
use crate::{ファイルごとの読み飛ばした区切り, 人物のフォルダーのreadError, 人物のフォルダーの問題, 人物の識別子, 人物定義, 読んだ人物のフォルダー};

impl 読み込み中の人物のフォルダー {
    /// このメソッドは、識別子の重なりと配置の参照先を確認し、問題が1つも無ければ読んだ人物のフォルダーにする。問題があれば、それまでの問題と合わせて全部を返す。
    pub(crate) fn try_確認して読んだフォルダーにする(mut self) -> Result<読んだ人物のフォルダー, 人物のフォルダーのreadError> {
        self.人物のファイルlist.sort_by(|左, 右| 左.識別子().cmp(右.識別子()).then_with(|| 左.ファイル().cmp(右.ファイル())));
        let 識別子の重なり = self.find識別子の重なり();
        // 読めなかった人物を指す配置を、フォルダーに無い人物を指すと誤って数えないため、読めないファイルがあるときは参照先を確認しない。
        let 配置の問題 = self.find配置の問題(self.問題list.is_empty());
        self.問題list.extend(識別子の重なり);
        self.問題list.extend(配置の問題);
        let (場面の条件の問題, 解いた条件listのlist) = self.solve場面の条件();
        self.問題list.extend(場面の条件の問題);
        if !self.問題list.is_empty() {
            return Err(人物のフォルダーのreadError::new(self.問題list));
        }
        let mut 読み飛ばした区切りlist = self
            .人物のファイルlist
            .iter()
            .filter(|ファイル| !ファイル.読んだ人物定義().読み飛ばした区切りの名前list().is_empty())
            .map(|ファイル| ファイルごとの読み飛ばした区切り::new(ファイル.ファイル().clone(), ファイル.読んだ人物定義().読み飛ばした区切りの名前list().to_vec()))
            .collect::<Vec<_>>();
        読み飛ばした区切りlist.sort_by(|左, 右| 左.ファイル().cmp(右.ファイル()));
        let mut 配置list = self.配置ファイル.map(|配置ファイル| 配置ファイル.配置list().to_vec()).unwrap_or_default();
        配置list.sort_by(|左, 右| 左.識別子().cmp(右.識別子()));
        let 人物定義list = self.人物のファイルlist.into_iter().map(|ファイル| ファイル.読んだ人物定義().定義().clone()).collect();
        Ok(読んだ人物のフォルダー::from確認済みの組(
            人物定義list,
            配置list,
            読み飛ばした区切りlist,
            self.進行の定義.unwrap_or_default(),
            解いた条件listのlist,
        ))
    }

    // 同じ識別子を持つファイルが2つ以上あれば、識別子ごとに1件の問題にする。人物のファイルは識別子の昇順に並べ終えている。
    fn find識別子の重なり(&self) -> Vec<人物のフォルダーの問題> {
        self.人物のファイルlist
            .chunk_by(|左, 右| 左.識別子() == 右.識別子())
            .filter(|同じ識別子の組| 同じ識別子の組.len() >= 2)
            .map(|同じ識別子の組| 人物のフォルダーの問題::識別子が重なる {
                識別子: 同じ識別子の組[0].識別子().clone(),
                ファイルlist: 同じ識別子の組.iter().map(|ファイル| ファイル.ファイル().clone()).collect(),
            })
            .collect()
    }

    // 配置の参照先と、書き添えた名前と、2回置かれた人物を調べる。参照先は、読めないファイルが無いときだけ確認する。
    fn find配置の問題(&self, 参照先を確認するか: bool) -> Vec<人物のフォルダーの問題> {
        let Some(配置ファイル) = &self.配置ファイル else {
            return Vec::new();
        };
        let mut 問題list = Vec::new();
        let mut 人物ごとの配置番号map: BTreeMap<&人物の識別子, Vec<usize>> = BTreeMap::new();
        for (位置, 配置) in 配置ファイル.配置list().iter().enumerate() {
            let 配置番号 = 位置 + 1;
            match (self.find人物定義(配置.識別子()), 配置.名前()) {
                (None, _) if 参照先を確認するか => 問題list.push(人物のフォルダーの問題::配置がフォルダーに無い人物を指す {
                    識別子: 配置.識別子().clone(), 配置番号
                }),
                (Some(人物), Some(配置の名前)) if 配置の名前 != 人物.名前() => {
                    問題list.push(人物のフォルダーの問題::配置の名前が人物の名前と合わない {
                        識別子: 配置.識別子().clone(),
                        配置の名前: 配置の名前.clone(),
                        人物の名前: 人物.名前().clone(),
                        配置番号,
                    });
                }
                _ => {}
            }
            人物ごとの配置番号map.entry(配置.識別子()).or_default().push(配置番号);
        }
        for (識別子, 配置番号list) in 人物ごとの配置番号map.into_iter().filter(|(_, 配置番号list)| 配置番号list.len() >= 2) {
            問題list.push(人物のフォルダーの問題::人物が複数回置かれた {
                識別子: 識別子.clone(), 配置番号list
            });
        }
        問題list
    }

    // 識別子の昇順に並べ終えた人物のファイルから、識別子が合う人物定義を探す。
    fn find人物定義(&self, 識別子: &人物の識別子) -> Option<&人物定義> {
        let 位置 = self.人物のファイルlist.binary_search_by(|ファイル| ファイル.識別子().cmp(識別子)).ok()?;
        self.人物のファイルlist.get(位置).map(|ファイル| ファイル.読んだ人物定義().定義())
    }
}
