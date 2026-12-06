* zork line comment
CLASS zcl_zork DEFINITION PUBLIC FINAL.
  PUBLIC SECTION.
    METHODS zork IMPORTING iv_count TYPE i RETURNING VALUE(rv_text) TYPE string.
ENDCLASS.

CLASS zcl_zork IMPLEMENTATION.
  METHOD zork.
    DATA lv_zork TYPE string. " zork trailing comment
    lv_zork = 'zork text'.
    rv_text = |zork { lv_zork } template|.
    IF iv_count > 0.
      WRITE `zork backquote`.
    ENDIF.
  ENDMETHOD.
ENDCLASS.
