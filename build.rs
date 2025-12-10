use std::io::Result;

fn main() -> Result<()> {
  let baseuri_substrait = "subprojects/substrait-protocol/proto/";
  let baseuri_mohair = "subprojects/mohair-protocol/proto/";

  prost_build::compile_protos(
    &[
       std::format!("{baseuri_substrait}/skyproto/substrait/plan.proto"),
       std::format!("{baseuri_substrait}/skyproto/substrait/capabilities.proto"),
       std::format!("{baseuri_substrait}/skyproto/substrait/algebra.proto"),
       std::format!("{baseuri_substrait}/skyproto/substrait/type.proto"),
       std::format!("{baseuri_substrait}/skyproto/substrait/type_expressions.proto"),
       std::format!("{baseuri_substrait}/skyproto/substrait/parameterized_types.proto"),
       std::format!("{baseuri_substrait}/skyproto/substrait/extended_expression.proto"),
       std::format!("{baseuri_substrait}/skyproto/substrait/function.proto"),
       std::format!("{baseuri_substrait}/skyproto/substrait/extensions/extensions.proto"),
       std::format!("{baseuri_mohair}/skyproto/mohair/algebra.proto"),
       std::format!("{baseuri_mohair}/skyproto/mohair/topology.proto"),
    ],
    &[baseuri_substrait, baseuri_mohair]
  )?;

  Ok(())
}
