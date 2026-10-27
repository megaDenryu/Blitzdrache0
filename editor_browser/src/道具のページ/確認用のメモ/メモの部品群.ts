import type { 確認用のメモの道具のコマンドの素データ } from '../../生成/確認用の道具.ts'
import { 押せるボタン, type 編集ファイルの窓口 } from '../../シェル/道具のページの契約/index.ts'
import { メモの入力欄 } from './メモの入力欄.ts'
import { メモの状態表示 } from './メモの状態表示.ts'
import type { 確認用のメモのページの状態 } from './確認用のメモのページの状態.ts'

// メモの部品群とは、確認用のメモの入力欄・送るボタン・状態表示を1つの配置のために作り、入力と送信と映し直しを結ぶものである。広い配置と狭い配置は、この部品群の置き方だけが違う。
export class メモの部品群 {
    readonly 入力欄: メモの入力欄
    readonly 送るボタン = new 押せるボタン('送る')
    readonly 状態表示 = new メモの状態表示()

    constructor(
        private readonly 状態: 確認用のメモのページの状態,
        private readonly 窓口: 編集ファイルの窓口<確認用のメモの道具のコマンドの素データ>,
    ) {
        this.入力欄 = new メモの入力欄(状態.下書き())
        this.入力欄.onInput(() => {
            状態.下書きを置く(this.入力欄.getValue())
            this.状態を映す()
        })
        this.送るボタン.onClick(() => void this.送る())
        this.状態を映す()
    }

    // エディターの文を映す。入力の途中の文があるときは、入力欄を書き換えない。
    映す(文: string): void {
        if (this.状態.サーバーの文を受ける(文)) this.入力欄.文を映す(文)
        this.状態を映す()
    }

    // 文全体を1つのコマンドの素データとして送る。送った結果の帯での知らせはシェルが行い、成功したときの映し直しは、送る操作が返る前に済んでいる。
    private async 送る(): Promise<void> {
        this.送るボタン.使えるかを設定する(false)
        await this.窓口.コマンドの列を送る([this.状態.下書き()])
        this.状態を映す()
    }

    private 状態を映す(): void {
        const 未送信か = this.状態.未送信か()
        this.状態表示.映す(未送信か)
        this.送るボタン.使えるかを設定する(未送信か)
    }
}
