function test_catalog_len()
    % TEST_CATALOG_LEN Replay the catalog size and check the index boundary.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given generated catalog rows, when counted, then the public size agrees.
%! text = fileread('tests/fixtures/exact.tsv');
%! expected = numel(regexp(text, '(?m)^catalog\t', 'match'));
%! assert(expected > 0);
%! [count, err] = ricemath.dimensional.catalog_len();
%! assert(isa(count, 'uint64'));
%! assert(isscalar(count));
%! assert(isempty(err));
%! assert(count, uint64(expected));
%! assert(ricemath.dimensional.catalog_len(), count);
%! [entry, err] = ricemath.dimensional.catalog(count - uint64(1));
%! assert(isempty(err));
%! assert(~isempty(entry.symbol));
%! [entry, err] = ricemath.dimensional.catalog(count);
%! assert(isempty(entry));
%! assert(err.kind_name, 'invalid_input');

%!test
%! % Given an unexpected input, when called, then argument validation rejects it.
%! try
%!     ricemath.dimensional.catalog_len(uint64(0));
%!     error('test:missing', 'Expected an input error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:dimensional:invalid_input');
%! end
