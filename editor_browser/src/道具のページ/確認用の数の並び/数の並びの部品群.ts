import type { 確認用の数の並びのコマンドの素データ } from '../../生成/確認用の道具.ts'
import type { 編集ファイルの窓口 } from '../../シェル/道具のページの契約/index.ts'
import { 数の一覧 } from './数の一覧.ts'
import { 数の操作部品 } from './数の操作部品.ts'
import type { 確認用の数の並びのページの状態 } from './確認用の数の並びのページの状態.ts'

// 数の並びの部品群とは、確認用の数の並びの一覧と操作部品を1つの配置のために作り、選択と送信と映し直しを結ぶものである。広い配置と狭い配置は、この部品群の置き方だけが違う。
export class 数の並びの部品群 {
    readonly 一覧 = new 数の一覧()
    readonly 操作: 数の操作部品
    private 数List: readonly number[] = []

    constructor(
        private readonly 状態: 確認用の数の並びのページの状態,
        窓口: 編集ファイルの窓口<確認用の数の並びのコマンドの素データ>,
    ) {
        this.操作 = new 数の操作部品(状態)
        this.一覧.配線する({
            on選ぶ: (位置) => {
                状態.位置を選ぶ(位置)
                this.映し直す()
            },
        })
        this.操作.配線する({
            on末尾へ足す: (値) => void 窓口.コマンドの列を送る([{ 種類: '末尾へ足す', 値 }]),
            on書き換える: (位置, 値) => void 窓口.コマンドの列を送る([{ 種類: '書き換える', 位置, 値 }]),
        })
    }

    映す(数List: readonly number[]): void {
        this.数List = 数List
        this.映し直す()
    }

    private 映し直す(): void {
        this.状態.並びの長さに合わせる(this.数List.length)
        this.一覧.映す(this.数List, this.状態.選んでいる位置())
        this.操作.映す()
    }
}
