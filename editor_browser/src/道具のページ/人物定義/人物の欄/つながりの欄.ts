import { div, DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import { 区画の見出しのクラス, 説明のクラス } from './style.css.ts'
import { つながりの行の列 } from './つながりの行の列.ts'
import { つながりの相手を足す欄 } from './つながりの相手を足す欄.ts'

// つながりの欄とは、人物が関わる相手を、相手ごとの行で書く欄のことである。相手は人物の一覧から選んで足し、相手の今の名前を出す。
export class つながりの欄 extends DivC {
    private readonly 行の列: つながりの行の列
    private readonly 足す欄: つながりの相手を足す欄

    constructor(状態: 人物定義のページの状態) {
        super({ class: 区画の枠のクラス })
        this.行の列 = new つながりの行の列(状態)
        this.足す欄 = new つながりの相手を足す欄(状態)
        this.childs([
            div({ class: 区画の見出しのクラス, text: 'つながり' }),
            div({ class: 説明のクラス, text: '相手の人物は、人物のフォルダーの人物から選ぶ。名前の控えは、書く人が読むための控えである' }),
            this.行の列,
            this.足す欄,
        ])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.行の列.映す(素データ.つながりlist)
        this.足す欄.映す(素データ.人物の一覧, 素データ.つながりlist.length)
    }
}
