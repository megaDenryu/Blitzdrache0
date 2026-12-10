import { DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'

// 場面の一覧とは、右サイドバーに出す、場面の番号・居場所・覆うマスの数・誤りの印の一覧のことである。
// 今は、素データを映す口の形だけを持ち、画面には何も出さない(印の属性だけを付ける)。
export class 場面の一覧 extends DivC {
    constructor(private readonly 状態: 人物定義のページの状態) {
        super()
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.setAttribute('data-scene-count', String(素データ.場面list.length))
    }
}
