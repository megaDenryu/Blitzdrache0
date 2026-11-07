import type {
    仕様カラム素データ,
    仕様シート素データ,
    仕様データの素データ,
    仕様バリアント素データ,
    値オブジェクト素データ,
} from '../../../生成/仕様編集.ts'
import { カラム型を文字列から作る, カラム型を文字列にする } from './カラム型.ts'
import { カラム定義 } from './カラム定義.ts'
import { バリアント定義 } from './バリアント定義.ts'
import { 仕様シート } from './仕様シート.ts'
import type { 仕様ファイル } from './仕様ファイル.ts'
import { 値オブジェクト定義 } from './値オブジェクト定義.ts'

// 編集モデル（クラス群）と通信の形（生成/仕様編集.ts の素データ）の間の変換。
// 取り込みも書き出しも送信もここを通す。形が食い違う余地を残さないためである。

export function ファイルを素データにする(ファイル: 仕様ファイル): 仕様データの素データ {
    return ファイル.map(シートを素データにする)
}

export function 素データからファイルを作る(素データ: readonly 仕様シート素データ[]): 仕様ファイル {
    return 素データ.map(素データからシートを作る)
}

export function シートを素データにする(シート: 仕様シート): 仕様シート素データ {
    return {
        id: シート.識別子,
        name: シート.シート名,
        unionName: シート.共用体名,
        description: シート.説明,
        valueObjects: シート.値オブジェクト一覧.map(値オブジェクトを素データにする),
        variants: シート.バリアント一覧.map(バリアントを素データにする),
    }
}

function 値オブジェクトを素データにする(値オブジェクト: 値オブジェクト定義): 値オブジェクト素データ {
    return {
        name: 値オブジェクト.名前,
        baseType: 値オブジェクト.基底型,
        options: 値オブジェクト.列挙選択肢 ? [...値オブジェクト.列挙選択肢] : undefined,
    }
}

function バリアントを素データにする(バリアント: バリアント定義): 仕様バリアント素データ {
    return {
        tag: バリアント.タグ,
        columns: バリアント.カラム一覧.map(カラムを素データにする),
        rows: バリアント.行一覧.map(行 => ({ ...行 })),
    }
}

function カラムを素データにする(カラム: カラム定義): 仕様カラム素データ {
    return {
        key: カラム.キー,
        type: カラム型を文字列にする(カラム.型),
        prefix: カラム.プレフィックス,
        options: カラム.列挙選択肢 ? [...カラム.列挙選択肢] : undefined,
    }
}

export function 素データからシートを作る(素データ: 仕様シート素データ): 仕様シート {
    return new 仕様シート(
        素データ.id,
        素データ.name,
        素データ.unionName,
        素データ.description,
        素データ.valueObjects.map(
            値オブジェクト =>
                new 値オブジェクト定義(
                    値オブジェクト.name,
                    値オブジェクト.baseType,
                    値オブジェクト.options ?? undefined,
                ),
        ),
        素データ.variants.map(
            バリアント =>
                new バリアント定義(
                    バリアント.tag,
                    バリアント.columns.map(
                        カラム =>
                            new カラム定義(
                                カラム.key,
                                カラム型を文字列から作る(カラム.type),
                                カラム.prefix ?? undefined,
                                カラム.options ?? undefined,
                            ),
                    ),
                    バリアント.rows.map(行 => ({ ...行 })),
                ),
        ),
    )
}
