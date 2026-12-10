import { DivC, 配線ポート, type I配線可能 } from 'sengen-ui'
import type { 行の内容 } from '../../モデル/プロジェクトの木/行の内容.ts'
import { 位置Map } from '../../モデル/プロジェクトの木/位置Map.ts'
import { ファイルの行 } from './ファイルの行.ts'
import { フォルダーの行 } from './フォルダーの行.ts'
import { 行の入れ物のクラス } from './style.css.ts'

export interface I行の入れ物配線 {
    on押した(行: 行の内容): void
}

type 行の部品 = フォルダーの行 | ファイルの行

// 行の入れ物とは、木の行の部品を、画面に出す順に入れておく所のことである。位置ごとに部品を1つ持ち、映すたびに、変わった行だけを更新し、増えた行だけを足し、消えた行だけを外す。
// 全行を作り直さないため、行を押した後や取り直した後も、キーボードのフォーカスが同じ行に残り、数千の行でも作り直しの費用がかからない。
export class 行の入れ物 extends DivC implements I配線可能<I行の入れ物配線> {
    private readonly _配線 = new 配線ポート<I行の入れ物配線>('行の入れ物')
    private 部品表 = new 位置Map<行の部品>()
    private 並んでいる部品List: 行の部品[] = []

    constructor() {
        super({ class: 行の入れ物のクラス })
    }

    配線する(配線: I行の入れ物配線): this {
        this._配線.配線する(配線)
        return this
    }

    映す(行List: readonly 行の内容[]): void {
        const 新しい部品List = 行List.map((行) => this.部品を用意する(行))
        const 残る部品Set = new Set(新しい部品List)
        this.並んでいる部品List.filter((部品) => !残る部品Set.has(部品)).forEach((部品) => 部品.delete())
        this.順を合わせる(新しい部品List, new Set(this.並んでいる部品List.filter((部品) => 残る部品Set.has(部品))))
        const 新しい表 = new 位置Map<行の部品>()
        新しい部品List.forEach((部品) => 新しい表.置く(部品.位置(), 部品))
        this.部品表 = 新しい表
        this.並んでいる部品List = 新しい部品List
    }

    // 同じ位置で行の種類が替わったときだけ、部品を作り直す。
    private 部品を用意する(行: 行の内容): 行の部品 {
        const 既存 = this.部品表.探す(行.位置)
        switch (行.行の種類) {
            case 'フォルダー':
                return 既存?.行の種類 === 'フォルダー' ? 既存.更新する(行) : new フォルダーの行(行).配線する({ on押した: (押した行) => this._配線.先.on押した(押した行) })
            case 'ファイル':
                return 既存?.行の種類 === 'ファイル' ? 既存.更新する(行) : new ファイルの行(行).配線する({ on押した: (押した行) => this._配線.先.on押した(押した行) })
        }
    }

    // 入れ物に付いている部品は、残る部品だけである。足りない部品を差し込み、順が違う部品だけを動かす。動かさない部品の要素は、入れ物の中に付いたままである。
    private 順を合わせる(新しい部品List: readonly 行の部品[], 付いている部品Set: Set<行の部品>): void {
        const 現在 = [...this.並んでいる部品List.filter((部品) => 付いている部品Set.has(部品))]
        新しい部品List.forEach((部品, 番号) => {
            if (現在[番号] === 部品) return
            if (付いている部品Set.has(部品)) {
                this.moveChildToIndex(部品, 番号)
                現在.splice(現在.indexOf(部品), 1)
            } else {
                this.insertChildAt(番号, 部品)
                付いている部品Set.add(部品)
            }
            現在.splice(番号, 0, 部品)
        })
    }
}
