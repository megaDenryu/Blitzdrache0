import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import { カラムのコピーを取る, バリアントを探す } from '../操作/対象のコピー.ts'
import type { カラム差分 } from '../編集モデル/カラム定義.ts'
import { カラムを変更するコマンド } from '../編集モデル/コマンド/カラムを変更するコマンド.ts'
import { 素データの操作へ包む } from '../編集モデル/コマンド/ファイルコマンド.ts'
import { バリアントの位置が詰まるか, type 消した要素 } from '../ページの状態/消した要素.ts'
import type { 欄の指定 } from './欄の指定.ts'
import { 選択肢に分ける } from './選択肢に分ける.ts'

export type カラムの項目 = 'キー' | '接頭辞' | '選択肢'

// カラムの欄とは、カラム1本の項目(キー・自動IDの接頭辞・列挙の選択肢)1つの欄の指定である。
// 変更先の行は、バリアントの見分けとそのカラム1本の素データである。カラムは識別子を持たないため、位置と下書きの行のコピーで指す。
export class カラムの欄 implements 欄の指定 {
    readonly 鍵: string
    readonly 呼び名: string

    constructor(
        private readonly 位置: バリアントの位置,
        private readonly カラム位置: number,
        private readonly 項目: カラムの項目,
    ) {
        this.鍵 = `${位置.シート識別子}/カラム/${位置.バリアント位置}/${カラム位置}/${項目}`
        this.呼び名 = `カラムの${項目}`
    }

    行を読む(ファイル: 仕様データの素データ): unknown {
        return カラムのコピーを取る(ファイル, this.位置, this.カラム位置)
    }

    値を読む(ファイル: 仕様データの素データ): string {
        const カラム = バリアントを探す(ファイル, this.位置)?.columns[this.カラム位置]
        if (カラム === undefined) return ''
        switch (this.項目) {
            case 'キー':
                return カラム.key
            case '接頭辞':
                return カラム.prefix ?? ''
            case '選択肢':
                return (カラム.options ?? []).join(',')
        }
    }

    位置が動くか(消した: 消した要素): boolean {
        if (消した.種類 === 'カラム') {
            return 消した.シート識別子 === this.位置.シート識別子 && 消した.バリアント位置 === this.位置.バリアント位置 && 消した.カラム位置 <= this.カラム位置
        }
        return バリアントの位置が詰まるか(消した, this.位置.シート識別子, this.位置.バリアント位置)
    }

    文を当てる(ファイル: 仕様データの素データ, 文: string): 仕様データの素データ {
        const コマンド = new カラムを変更するコマンド(this.位置.シート識別子, this.位置.バリアント位置, this.カラム位置, this.差分(文))
        return 素データの操作へ包む(コマンド)(ファイル)
    }

    private 差分(文: string): カラム差分 {
        switch (this.項目) {
            case 'キー':
                return { キー: 文 }
            case '接頭辞':
                return { プレフィックス: 文 }
            case '選択肢':
                return { 列挙選択肢: 選択肢に分ける(文) }
        }
    }
}
