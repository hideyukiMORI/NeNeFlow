# ADR 0094　包含と排他の条件経路を共通化する

受理　2026-12-21　#167　ED-053

[OMG BPMN 2.0.2 §10.6](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=321) に従い、包含ゲートウェイは菱形の中に円で表す。分岐で複数の経路を選べることが排他との違い。合流を含め実行や条件の評価はしない。

工程の意味は NodeKind::Inclusive と NodeKind::Exclusive で区別する。送出元の既定経路・宣言順・明記された送出順は同じ構造なので、FlowSource::Exclusive を FlowSource::Branch に一般化する。経路種別の差を報告するときは「排他・包含分岐」とそれ以外、工程ごとの違いは個別の種類を示す。Flow の内部 Rust API が変わるが、既存文書の XML 表現は変えない。包含の新規配置、複合ゲートウェイは範囲外。
