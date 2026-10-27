// 選択肢の入力欄に打った文(コンマ区切り)を、前後の空白を除いた空でない選択肢の並びに分ける。
export function 選択肢に分ける(入力値: string): readonly string[] {
    return 入力値
        .split(',')
        .map((項目) => 項目.trim())
        .filter((項目) => 項目 !== '')
}
