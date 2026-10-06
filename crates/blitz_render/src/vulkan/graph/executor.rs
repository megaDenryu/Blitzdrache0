//! グラフ実行器: パス列を宣言順に走査し、バリアを発行してからパスを記録する。
//! バリア発行の呼び出しはここ(`barrier_apply::バリア発行器`経由)に集約する
//! （参照: `_doc/設計/レンダーグラフ.md`「M5のDoD対応」）。パス前後のGPU
//! タイムスタンプ書き込み(判断30)もここに集約し、呼び出し元へパスのクエリの対応の並びを返す。
//!
//! 積み先と計測のクエリプールを構築時に受けて保持するのは、走査の各工程へこの2つを引数で運ばせないためである。
//! `クエリプール`が`Some`ならパス前後にタイムスタンプを書く。

mod pass_record;

use ash::vk;

use super::barrier_apply::バリア発行器;
use super::barrier_derivation::{self, 地点別バリア};
use super::buffer_barrier_derivation;
use super::builder::グラフ;
use super::pass_resource_usage::パスリソース使用;
use super::timestamp_write::{クエリ開始添字を求める, タイムスタンプを書く};
use crate::vulkan::command_sink::GPU命令の積み先;
use crate::vulkan::gpu_timing::パスのクエリの対応;

pub(crate) struct グラフ実行器<'デバイス> {
    積み先: GPU命令の積み先<'デバイス>,
    クエリプール: Option<vk::QueryPool>, // 計測が有効なフレームだけ`Some`
}

impl<'デバイス> グラフ実行器<'デバイス> {
    pub(crate) fn 生成する(積み先: GPU命令の積み先<'デバイス>, クエリプール: Option<vk::QueryPool>) -> Self {
        Self { 積み先, クエリプール }
    }

    /// グラフを実行し、コマンドバッファへ記録する。グラフはここで消費される。
    /// 返るのはパスのクエリの対応の並びであり、計測無効の実行では空配列になる。
    pub(crate) fn グラフを積む(&self, グラフ: グラフ<'_>) -> Vec<パスのクエリの対応> {
        let (画像レジストリ, バッファレジストリ, 画像初期状態表, バッファ初期状態表, 最終用途表, パス列) = グラフ.分解する();

        let リソース使用列: Vec<パスリソース使用> = パス列.iter().map(パスリソース使用::from).collect();
        let 地点別画像バリア列 = barrier_derivation::バリアを導出する(&画像初期状態表, &リソース使用列, &最終用途表);
        let パスごとのバッファバリア = buffer_barrier_derivation::バッファバリアを導出する(&バッファ初期状態表, &リソース使用列);

        let mut 地点別画像バリア列 = 地点別画像バリア列.into_iter();
        let mut パス順のバッファバリア = パスごとのバッファバリア.パス順に読み出す();
        let mut バリア発行器 = バリア発行器::生成する(self.積み先, &画像レジストリ, &バッファレジストリ);
        let mut 計測マッピング = Vec::new();
        for (パス添字, パス) in パス列.into_iter().enumerate() {
            let 地点別: 地点別バリア = 地点別画像バリア列.next().unwrap_or_else(|| panic!("パス数とバリア導出結果の数が一致しない(実装のバグ)"));
            let バッファバリア一覧 = パス順のバッファバリア.next().unwrap_or_else(|| panic!("パス数とバッファバリア導出結果の数が一致しない(実装のバグ)"));
            バリア発行器.バリアを発行する(&地点別.バリア一覧, バッファバリア一覧);

            let パス名 = パス.名前;
            let クエリ開始添字 = クエリ開始添字を求める(パス添字);
            if let Some(pool) = self.クエリプール {
                タイムスタンプを書く(self.積み先, pool, クエリ開始添字);
                計測マッピング.push(パスのクエリの対応::生成する(パス名, クエリ開始添字));
            }
            pass_record::パスを記録する(self.積み先, &画像レジストリ, &バッファレジストリ, パス);
            if let Some(pool) = self.クエリプール {
                タイムスタンプを書く(self.積み先, pool, クエリ開始添字 + 1);
            }
        }

        let 終端: 地点別バリア = 地点別画像バリア列.next().unwrap_or_else(|| panic!("グラフ終端のバリア導出結果が欠けている(実装のバグ)"));
        バリア発行器.バリアを発行する(&終端.バリア一覧, &[]);

        計測マッピング
    }
}
