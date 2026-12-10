import { div, DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 文のラベル } from '../共通/文のラベル.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import { 知らない区切りの項目 } from './知らない区切りの項目.ts'
import { 項目の列のクラス, 見出しのクラス, 説明のクラス } from './style.css.ts'

const 説明の文 = '読み込みもゲームも使わない区切りである。ここでは読むだけで、編集できない。保存しても、中身は書かれた文字のまま、同じ位置に残る'

// 知らない区切りの一覧とは、「人物」の表示の右サイドバーに出す、知らない区切りの名前と書かれた文字を、読むだけで並べた一覧のことである。
// 行は入力欄を持たないので、区切りのListが変わったときだけ作り直す。
export class 知らない区切りの一覧 extends DivC {
    private readonly 見出し = new 文のラベル({ class: 見出しのクラス })
    private readonly 項目の列 = div({ class: 項目の列のクラス })
    private 区切りの指紋 = ''

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 区画の枠のクラス })
        this.childs([this.見出し, div({ class: 説明のクラス, text: 説明の文 }), this.項目の列])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.見出し.文を置く(`知らない区切り ${素データ.知らない区切りlist.length}件`)
        const 指紋 = JSON.stringify(素データ.知らない区切りlist)
        if (指紋 === this.区切りの指紋) return
        this.区切りの指紋 = 指紋
        this.項目の列.clearChildren().childs(素データ.知らない区切りlist.map((区切り) => new 知らない区切りの項目(区切り)))
    }
}
