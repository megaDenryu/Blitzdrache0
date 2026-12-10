import { div, DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 文のラベル } from '../共通/文のラベル.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import { 警告の行 } from './警告の行.ts'
import { 警告の行の列のクラス, 見出しのクラス } from './style.css.ts'

// 警告の一覧とは、右サイドバーに出す、警告の種類と文の一覧のことである。場面を指す警告には、その場面を選ぶボタンを出す。
// 警告は核が求めて素データに載せたものであり、ここでは数えない。件数は、素データの警告のListの長さである。
// 行は入力欄を持たないので、警告のListが変わったときだけ作り直す(押したボタンのフォーカスを、映し直しで失わないため)。
export class 警告の一覧 extends DivC {
    private readonly 見出し = new 文のラベル({ class: 見出しのクラス })
    private readonly 行の列 = div({ class: 警告の行の列のクラス })
    private 警告の指紋 = ''

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 区画の枠のクラス })
        this.childs([this.見出し, this.行の列])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.見出し.文を置く(`警告 ${素データ.警告list.length}件`)
        const 指紋 = JSON.stringify(素データ.警告list)
        if (指紋 === this.警告の指紋) return
        this.警告の指紋 = 指紋
        this.行の列.clearChildren().childs(素データ.警告list.map((警告) => new 警告の行(警告, this.状態)))
    }
}
