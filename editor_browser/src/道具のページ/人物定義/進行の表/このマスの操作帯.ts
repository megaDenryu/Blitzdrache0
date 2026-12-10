import { DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { このマスだけの場面を足すコマンド } from './このマスだけの場面を足すコマンド.ts'
import { マスの説明のクラス, 操作帯のクラス } from './style.css.ts'
import { 文のラベル } from './文のラベル.ts'

// このマスの操作帯とは、進行の表の上に置く、選んでいるマスの呼び名と、「このマスだけの場面を足す」ボタンを並べた帯のことである。
// ボタンは、マスを選んでいるときだけ押せる。
export class このマスの操作帯 extends DivC {
    private readonly マスの説明 = new 文のラベル({ class: マスの説明のクラス })
    private readonly 足すボタン: 押せるボタン

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 操作帯のクラス })
        this.足すボタン = new 押せるボタン('このマスだけの場面を足す').onClick(() => this.足す())
        this.childs([this.マスの説明, this.足すボタン])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        const マス = this.状態.選んでいるマス()
        const 表 = 素データ.進行の表
        const 呼び名 = マス === undefined ? undefined : `${表.章の名前list[マス.章]} × ${表.時間帯の名前list[マス.時間帯]}`
        this.マスの説明.文を置く(呼び名 === undefined ? '表のマスを押すと、そのマスだけの場面を足せる' : `選んでいるマス: ${呼び名}`)
        this.足すボタン.使えるかを設定する(呼び名 !== undefined)
    }

    private 足す(): void {
        const 素データ = this.状態.映した素データ()
        const マス = this.状態.選んでいるマス()
        const コマンド = 素データ === undefined || マス === undefined ? undefined : このマスだけの場面を足すコマンド(素データ, マス)
        if (コマンド !== undefined) this.状態.操作を渡す(コマンド)
    }
}
