# Makes of spec/ugi.types.schema.json what cargo-typify turns into a good public interface.
# None of it changes what the types write or read. Needs --slurpfile docs tools/docs.json.

def value_types: ["boolean", "integer", "number", "string"];

# `Option` and `Error` would hide the names of the standard library.
def renamed: {"Option": "EngineOption", "Error": "EngineError"}[.] // .;

# Gives the type at this place a name of its own.
def named($path; $name):
  getpath($path) as $type
  | .["$defs"][$name] = ($type + {title: $name})
  | setpath($path; {"$ref": "#/$defs/\($name)"});

# The root only lists the methods; no message looks like it.
{"$schema", "$defs"}

# Answers without fields, and what the session looks at by itself.
| del(.["$defs"]["PingParams", "PingResult", "SetOptionsResult", "PonderHitResult"])
| del(.["$defs"].ProgressParams.properties.search)
| del(.["$defs"].ProgressParams.required)

| named(["$defs", "Rules", "properties", "ruleset"]; "Ruleset")
| named(["$defs", "ErrorData", "properties", "kind"]; "ErrorKind")
| named(["$defs", "Option", "properties", "min"]; "OptionBound")
| named(["$defs", "Option", "properties", "max"]; "OptionBound")
| named(["$defs", "Status", "properties", "reason"]; "StatusReason")
# Both the default of an option and what it is set to.
| .["$defs"].OptionValue = {title: "OptionValue", type: value_types}

# The schema leaves the explanations to the text of the protocol.
| reduce ($docs[0] | to_entries[]) as {$key, $value} (.;
    ($key / ".") as [$type, $field]
    | ["$defs", $type] + (if $field then ["properties", $field] else [] end) as $path
    | if getpath($path) then setpath($path + ["description"]; $value)
      else error("nothing is named \($key)") end)

| walk(
    if type != "object" then .
    # A regular expression would need a crate for them, a least length types of their own.
    # The library looks at both in what it reads (src/check.rs).
    else del(.pattern?, .minLength?)
      | if .type? == value_types and .title? == null then {"$ref": "#/$defs/OptionValue"}
        # Moves are text in every message; the enum `Move` is what they are parsed into.
        elif .["$ref"]? == "#/$defs/Move" then {type: "string"}
        # Without `null`, typify makes no difference between a list that is absent and an empty one.
        elif (.properties? | type) == "object" then
          (.required // []) as $required
          | .properties |= with_entries(
              if .value.type? == "array" and (.key | IN($required[]) | not)
              then .value.type = ["array", "null"] else . end)
        else . end
    end)

| del(.["$defs"].Move)
| .["$defs"] |= with_entries(.key |= renamed | .value.title |= renamed)
| walk(
    if type == "object" and (.["$ref"]? | type) == "string"
    then .["$ref"] |= (ltrimstr("#/$defs/") | "#/$defs/" + renamed) else . end)
