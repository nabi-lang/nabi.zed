; Run buttons for tasks.json. Captures without a leading `_` become
; $ZED_CUSTOM_<name> in the tasks.

; `fn main` of a file: run the program.
((source_file
  (function_item
    name: (identifier) @run @_main
    (#eq? @_main "main")))
  (#set! tag nabi-main))

; A `#[test]` function at the top of a file; other attributes and
; comments may sit between them.
((source_file
  (attribute_item
    (attribute
      name: (identifier) @_test
      (#eq? @_test "test")))
  .
  [
    (attribute_item)
    (line_comment)
    (block_comment)
  ]*
  .
  (function_item
    name: (identifier) @run @nabi_test))
  (#set! tag nabi-test))

; A `#[test]` function in an inline module of the file.
((source_file
  (mod_item
    name: (identifier) @nabi_test_module
    body: (declaration_list
      (attribute_item
        (attribute
          name: (identifier) @_test
          (#eq? @_test "test")))
      .
      [
        (attribute_item)
        (line_comment)
        (block_comment)
      ]*
      .
      (function_item
        name: (identifier) @run @nabi_test))))
  (#set! tag nabi-module-test))

; An inline `mod tests` of the file: every test in it.
((source_file
  (mod_item
    name: (identifier) @run @nabi_test_module
    body: (declaration_list)
    (#eq? @nabi_test_module "tests")))
  (#set! tag nabi-module-tests))
