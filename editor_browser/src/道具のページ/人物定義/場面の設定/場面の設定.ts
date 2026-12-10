import { DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'

// 場面の設定とは、右サイドバーに出す、選んでいる場面の条件・居場所・様子を直す区画のことである。
// 今は、素データを映す口の形だけを持ち、画面には何も出さない(印の属性だけを付ける)。
export class 場面の設定 extends DivC {
    constructor(private readonly 状態: 人物定義のページの状態) {
        super()
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.setAttribute('data-scene-count', String(素データ.場面list.length))
    }
}
