(line_comment) @comment
(block_comment) @comment

(string_literal) @string
(char_literal) @string
(escape_sequence) @string.escape

(integer_literal) @number
(float_literal) @number
(boolean_literal) @boolean

"fn" @keyword.function
"let" @keyword.storage
"mut" @keyword.storage.modifier
"const" @keyword.storage
"struct" @keyword.storage
"enum" @keyword.storage
"impl" @keyword.storage
"use" @keyword.import
"return" @keyword.return
"if" @keyword
"else" @keyword
"for" @keyword
"in" @keyword
"while" @keyword
"loop" @keyword
"match" @keyword
"break" @keyword
"continue" @keyword
"as" @keyword
"pub" @keyword
"mod" @keyword

((identifier) @keyword
  (#any-of? @keyword "tweak" "query" "entity" "parallel" "shared" "lock" "select" "borrow" "region" "defer" "concurrent" "spawn" "proc"))

((identifier) @function.builtin
  (#any-of? @function.builtin "print" "assert" "to_int" "sin" "cos" "tan" "asin" "acos" "atan" "atan2" "sinh" "cosh" "sqrt" "abs" "rem_euclid"))

(type_identifier) @type
(primitive_type) @type.builtin

((identifier) @type.builtin
  (#any-of? @type.builtin "int" "float" "bool" "str" "Ecs" "Vec" "Bytes"))

(function_item name: (identifier) @function)
(call_expression function: (identifier) @function)
(call_expression function: (field_expression field: (field_identifier) @function.method))

(field_identifier) @property
(self) @variable.special
(identifier) @variable

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

[
  ","
  ";"
  ":"
  "::"
  "."
] @punctuation.delimiter

[
  "->"
  "=>"
  "="
  "=="
  "!="
  "<"
  ">"
  "<="
  ">="
  "+"
  "-"
  "*"
  "/"
  "&&"
  "||"
  "!"
  "+="
  "-="
] @operator
