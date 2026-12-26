"""KiCad schematic parsing for netlist comparison."""

from cua_bench.netlist_compare import compare_schematic_to_netlist, parse_kicad_schematic

NETLIST = """
(export (version "E")
  (components
    (comp (ref "R1") (value "10k") (libsource (lib "Device") (part "R")))))
"""

SCHEMATIC = """
(kicad_sch (version 20231120)
  (symbol {lib_name} (lib_id "Device:R")
    (property "Reference" "R1")
    (property "Value" "10k")))
"""


def test_a_symbol_with_a_lib_name_is_a_component():
    # KiCad writes lib_name before lib_id when the schematic's cached symbol
    # differs from the library's.
    schematic = SCHEMATIC.format(lib_name='(lib_name "R_1")')

    assert parse_kicad_schematic(schematic) == parse_kicad_schematic(SCHEMATIC.format(lib_name=""))
    assert compare_schematic_to_netlist(schematic, NETLIST) == 1.0


def test_library_symbol_definitions_are_not_components():
    schematic = '(kicad_sch (lib_symbols (symbol "Device:R" (property "Reference" "R"))))'

    assert parse_kicad_schematic(schematic)["components"] == []
