# Adjusts the vendored spec (as JSON) before openapi-generator sees it. Every change is here, so
# spec/openapi.yaml stays an exact copy of the published one. Anything the overlay relies on is
# checked, so a spec change that breaks an assumption fails the run instead of the generated code.

def prefix: "#/components/schemas/";
def ref($name): {"$ref": (prefix + $name)};
def check($ok; $message): if $ok then . else error("overlay: " + $message) end;

# Points every $ref to $from at $to, and drops $from.
def merge_schema($from; $to):
  check(.components.schemas | has($from) and has($to); "\($from) or \($to) is gone")
  | del(.components.schemas[$from])
  | walk(if type == "object" and .["$ref"]? == prefix + $from then .["$ref"] = prefix + $to else . end);

# The same enum under several names becomes one Rust type.
def merge_enum($from; $to):
  check((.components.schemas[$from].enum - .components.schemas[$to].enum) == [];
    "\($from) has values that \($to) lacks")
  | merge_schema($from; $to);

# `null` adds nothing to an optional field: both absent and null are `None`. A required field that
# may be null becomes optional. A null inside an array can't be dropped, so it needs x-rust-type.
def is_nullable:
  type == "object"
  and ((.type? | type == "array" and index("null") != null)
    or (.oneOf? | type == "array" and any(.[]; .type? == "null")));

def drop_null:
  if type == "object" and is_nullable then
    if .oneOf? then
      (.oneOf | map(select(.type? != "null"))) as $rest
      | check($rest | length == 1; "a nullable oneOf has several variants")
      | del(.oneOf) + $rest[0]
    else
      .type -= ["null"]
      | check(.type | length == 1; "a field has several types")
      | .type = .type[0]
    end
  else . end;

def optional_if_nullable:
  if type == "object" and (.properties? | type == "object") and (.required? | type == "array") then
    .properties as $properties
    | .required |= map(select(. as $name | $properties[$name] | is_nullable | not))
  else . end;

def has_nullable_items:
  type == "object" and (has("x-rust-type") | not) and (.items? | is_nullable);

# The generator turns the newlines of a description into spaces, which breaks tables, lists and
# paragraphs, so lines are separated by U+2028 and generate.sh splits them again. Paragraphs and list
# items are wrapped at 92 columns, which leaves room for a field's indented `/// `.
def starts_block: test("^\\s*([-*+>] |#+ |[0-9]+[.)] |[|]|$)");

def wrap_line:
  if startswith("|") or length <= 92 then .
  else
    capture("^(?<indent>\\s*(?<bullet>[-*+] )?)(?<text>.*)$")
    | (.indent | gsub("[^ ]"; " ")) as $hang
    # A word that would start a list or a heading stays with the word before it.
    | (.text | gsub(" (?<word>([-*+>]|#+|[0-9]+[.)])( |$))"; "\u00a0\(.word)")) as $text
    | reduce ($text | splits(" +")) as $word ({lines: [], line: null};
        if .line == null then .line = $word
        elif (.line + " " + $word | length) <= 92 - ($hang | length) then .line += " " + $word
        else .lines += [.line] | .line = $word end) as $wrapped
    | .indent + ($wrapped.lines + [$wrapped.line] | join("\u2028" + $hang) | gsub("\u00a0"; " "))
  end;

def format_doc:
  reduce (split("\n")[] | sub("\\s+$"; "")) as $line ([];
    if length == 0 or .[-1] == "" or ($line | starts_block) or (.[-1] | startswith("|"))
    then . + [$line]
    else .[-1] += " " + ($line | ltrimstr(" ")) end)
  | map(wrap_line) | join("\u2028");

# Requests and responses are hand-written methods; only the models are generated.
.paths = {}

# One `Layer` and one `Source` for v1 and v2, for queries and results.
| .components.schemas.layer = {
    type: "string",
    description: "A geocoding data layer. Points of interest are `venue` in v1 and `poi` in v2.",
    enum: (.components.schemas.geocodingLayer.enum + .components.schemas.LayerId.enum | unique)
  }
| merge_enum("geocodingLayer"; "layer")
| merge_enum("LayerId"; "layer")
| .components.schemas.source = .components.schemas.SourceId
| merge_enum("SourceId"; "source")
| merge_enum("geocodingSource"; "source")
| .components.schemas.geocodingGeoJSONProperties.properties.layer = ref("layer")
| .components.schemas.PropertiesV2.properties.layer = ref("layer")

# One costing model enum for every routing endpoint.
| merge_enum("matrixCostingModel"; "costingModel")
| merge_enum("isochroneCostingModel"; "costingModel")
| merge_enum("mapMatchCostingModel"; "costingModel")
| merge_enum("nearestRoadsCostingModel"; "costingModel")

# Names that differ only in case.
| merge_schema("Coordinate"; "coordinate")

# An inline copy of PropertiesV2.
| .components.schemas.Feature_PropertiesV2.properties.properties = ref("PropertiesV2")

# The method decides the response format (`route` or `route_osrm`), so it isn't a request field.
| check(.components.schemas.extendedDirectionsOptions.properties | has("format"); "format moved")
| del(.components.schemas.extendedDirectionsOptions.properties.format)

# Query types: src/geocoding.rs writes these by hand, for GET and bulk requests alike.
| .components.schemas |= with_entries(select(.key | test("^(search|reverse)[A-Z]|^bulkSearchRequest$") | not))

# `oneOf`s the generator turns into empty or flattened structs: src/unions.rs writes them by hand.
| def hand_written($ref; $rust_type; $kind):
    check(.components.schemas | has($ref); "\($ref) is gone")
    | .components.schemas[$ref] as $schema
    | del(.components.schemas[$ref])
    | walk(if type == "object" and .["$ref"]? == prefix + $ref
        then {type: $kind, "x-rust-type": $rust_type} + ($schema | {description}) else . end);
  hand_written("speedLimit"; "models::SpeedLimit"; "object")
| hand_written("linearCostFactors"; "Vec<models::LinearCostFactor>"; "array")
| check(.components.schemas.locateAccessRestriction.allOf[1].properties.value | has("oneOf");
    "locateAccessRestriction.value changed")
| .components.schemas.locateAccessRestriction.allOf[1].properties.value
    |= {type: "object", description, "x-rust-type": "models::RestrictionValue"}
| check(.components.schemas.locateEdgeInfo.properties.levels.items | has("oneOf"); "levels changed")
| .components.schemas.locateEdgeInfo.properties.levels
    |= (."x-rust-type" = "Vec<models::LevelOrRange>" | .items = {type: "number"})

# Shapes JSON Schema can express and the generator can't.
| .components.schemas.HeightResponse.properties.height."x-rust-type" = "Vec<Option<f64>>"
| .components.schemas.HeightResponse.properties.range_height."x-rust-type" = "Vec<(f64, Option<f64>)>"
| .components.schemas.HeightResponse.properties.range_height.items = {type: "array", items: {type: "number"}}
| .components.schemas.Point.properties.coordinates."x-rust-type" = "[f64; 2]"
# Unmatched trace points are null, and a null inside an array needs x-rust-type.
| .components.schemas.osrmMapMatchResponse.allOf[1].properties.tracepoints."x-rust-type" = "Vec<Option<models::OsrmTracepoint>>"
| walk(if type == "object" and (.bbox? | type == "object") and .bbox.maxItems == 4
    then .bbox."x-rust-type" = "[f64; 4]" else . end)

| (.components.schemas.HeightResponse.properties.height.items.type) = "number"
| check([.. | select(has_nullable_items)] == []; "an array has nullable items; give it an x-rust-type")
| walk(optional_if_nullable)
| walk(drop_null)

# 64-bit numbers throughout: OSM IDs are outgrowing i32, and f32 rounds decimal values.
| walk(if type == "object" and .type? == "integer" then .format = "int64"
    elif type == "object" and .type? == "number" then .format = "double"
    else . end)

| walk(if type == "object" and (.description? | type == "string")
    then .description |= (sub("\\s+$"; "") | format_doc) else . end)
