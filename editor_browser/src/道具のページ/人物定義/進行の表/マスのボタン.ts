import { ButtonC } from 'sengen-ui'
import { ボタンのクラス } from '../../../シェル/道具のページの契約/index.ts'
import type { マスの表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { マスの属性, マスの隠れた場面のクラス, マスのクラス } from './style.css.ts'
import { 場面の色, 場面の色の上の文字の色 } from '../共通/場面の色.ts'
import { 文のラベル } from '../共通/文のラベル.ts'

// マスの見せ方とは、マスのボタンへ映すとき、素データのマスのほかに要る、選択の状況と呼び名のことである。
export interface マスの見せ方 {
    readonly 選んでいる場面: number | undefined
    readonly 選んでいるマスか: boolean
    readonly 呼び名: string
}

// マスのボタンとは、進行の表のマス1つのことである。選ばれる場面の番号(1から)と、隠れている場面の番号を出す。押すと、このマスを選ぶ。
// 色だけに頼らず番号を出す。当たる場面の無いマスは空にして、警告の色の縁を付ける。
// 選んでいる場面が選ばれるマスは実線、選んでいる場面が合うが後の場面に隠れるマスは点線で縁取る。
export class マスのボタン extends ButtonC {
    private readonly 番号の欄 = new 文のラベル()
    private readonly 隠れた場面の欄 = new 文のラベル({ class: マスの隠れた場面のクラス })
    private 見せ方の鍵 = ''

    constructor(章: number, 時間帯: number, 状態: 人物定義のページの状態) {
        super({ class: [ボタンのクラス, マスのクラス] })
        this.onClick(() => 状態.マスを選ぶ(章, 時間帯))
        this.childs([this.番号の欄, this.隠れた場面の欄])
    }

    映す(マス: マスの表示用の素データ | undefined, 見せ方: マスの見せ方): void {
        const 選ばれる場面 = マス?.選ばれる場面 ?? null
        const 隠れた場面List = (マス?.合う場面list ?? []).filter((場面) => 場面 !== 選ばれる場面)
        const 関係 = this.選んでいる場面との関係(マス, 選ばれる場面, 見せ方.選んでいる場面)
        const 説明 = this.説明(見せ方.呼び名, 選ばれる場面, 隠れた場面List)
        const 鍵 = JSON.stringify([選ばれる場面, 隠れた場面List, 関係, 見せ方.選んでいるマスか, 説明])
        if (鍵 === this.見せ方の鍵) return
        this.見せ方の鍵 = 鍵
        this.番号の欄.文を置く(選ばれる場面 === null ? '' : String(選ばれる場面 + 1))
        this.隠れた場面の欄.文を置く(隠れた場面List.length === 0 ? '' : `隠れ ${隠れた場面List.map((場面) => 場面 + 1).join('・')}`)
        this.setStyleCSS(選ばれる場面 === null ? { backgroundColor: '', color: '' } : { backgroundColor: 場面の色(選ばれる場面), color: 場面の色の上の文字の色 })
        this.toggleAttribute(マスの属性.当たる場面なし.attribute, 選ばれる場面 === null, マスの属性.当たる場面なし.value)
        this.toggleAttribute(マスの属性.選んでいるマス.attribute, 見せ方.選んでいるマスか, マスの属性.選んでいるマス.value)
        this.toggleAttribute(マスの属性.選んでいる場面との関係.attribute, 関係 !== undefined, 関係 ?? '')
        this.setAttribute('aria-label', 説明)
        this.setTooltip(説明)
    }

    private 選んでいる場面との関係(マス: マスの表示用の素データ | undefined, 選ばれる場面: number | null, 選んでいる場面: number | undefined): string | undefined {
        const 値 = マスの属性.選んでいる場面との関係.value
        if (マス === undefined || 選んでいる場面 === undefined) return undefined
        if (選ばれる場面 === 選んでいる場面) return 値.選ばれる
        return マス.合う場面list.includes(選んでいる場面) ? 値.隠れて合う : undefined
    }

    private 説明(呼び名: string, 選ばれる場面: number | null, 隠れた場面List: readonly number[]): string {
        if (選ばれる場面 === null) return `${呼び名}: 当たる場面が無い`
        const 隠れた説明 = 隠れた場面List.length === 0 ? '' : `(場面${隠れた場面List.map((場面) => 場面 + 1).join('・')}も合うが隠れる)`
        return `${呼び名}: 場面${選ばれる場面 + 1}が選ばれる${隠れた説明}`
    }
}
