Implement the ten MATLAB slice and buffer wrappers through the existing generator and gateway.
Write shape and error tests first, then regenerate wrappers and run focused checks.
Keep changes within the named implementation files plus this required worker record.
Base generator skips thirteen functions; include echelon_form, parse_dimension, and find to meet the empty skipped-list criterion.
Added test_shapes.m first: all ten wrappers, float bits, column buffers, empty slices and invalid lengths.
