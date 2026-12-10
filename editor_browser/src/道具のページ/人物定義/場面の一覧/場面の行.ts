import { ButtonC } from 'sengen-ui'
import { ボタンのクラス } from '../../../シェル/道具のページの契約/index.ts'
import type { 場面の表示用の素データ } from '../../../生成/人物定義.ts'
import { 文のラベル } from '../進行の表/文のラベル.ts'
import { 居場所のクラス, 場面の名前のクラス, 場面の行のクラス, 行の誤りのクラス, 行の誤りの属性, 行の選択の属性, 覆うマスの数のクラス } from './style.css.ts'
import { 場面の色見本 } from './場面の色見本.ts'

// 場面の行とは、場面の一覧の、場面1つの行のことである。番号(1から)・居場所・覆うマスの数・誤りの印と理由を出し、押すと、この場面を選ぶ。
// 番号は、色見本と文の両方で出す。色だけに頼らないためである。
export class 場面の行 extends ButtonC {
    private readonly 色見本 = new 場面の色見本()
    private readonly 名前 = new 文のラベル({ class: 場面の名前のクラス })
    private readonly 居場所 = new 文のラベル({ class: 居場所のクラス })
    private readonly 覆うマスの数 = new 文のラベル({ class: 覆うマスの数のクラス })
    private readonly 誤り = new 文のラベル({ class: 行の誤りのクラス })

    constructor(選ぶ: () => void) {
        super({ class: [ボタンのクラス, 場面の行のクラス] })
        this.onClick(選ぶ)
        this.childs([this.色見本, this.名前, this.居場所, this.覆うマスの数, this.誤り])
    }

    // 覆うマスの数が undefined のとき(進行の定義が読めていない)は、数を出さない。
    映す(番号: number, 場面: 場面の表示用の素データ, 選んでいるか: boolean, 覆うマスの数: number | undefined): void {
        this.色見本.色を置く(番号)
        this.名前.文を置く(`場面${番号 + 1}`)
        this.居場所.文を置く(場面.居場所 ?? '(居場所なし)')
        this.覆うマスの数.文を置く(覆うマスの数 === undefined ? '' : `${覆うマスの数}マス`)
        this.誤り.文を置く(場面.条件の誤りlist.length === 0 ? '' : `誤り: ${場面.条件の誤りlist.join(' / ')}`)
        this.toggleAttribute(行の選択の属性.attribute, 選んでいるか, 行の選択の属性.value.選択中)
        this.toggleAttribute(行の誤りの属性.attribute, 場面.条件の誤りlist.length > 0, 行の誤りの属性.value.誤りあり)
    }
}
