function test_part1()
    % TEST_PART1 Check scalar bindings, broadcasting, errors, and wrapper coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one Rust fixture_results run, never handwritten values.
%! fid = fopen(getenv('RICEMATH_DIMENSIONAL_RESULTS'), 'r');
%! assert(fid >= 0);
%! cleanup = onCleanup(@() fclose(fid));
%! seen = {};
%! while true
%!     line = fgetl(fid);
%!     if ~ischar(line), break; end
%!     fields = strsplit(line, char(9));
%!     if numel(fields) < 7 || ~strcmp(fields{1}, 'R'), continue; end
%!     name = fields{3};
%!     if ~any(strcmp(name, {'reynolds', 'prandtl', 'schmidt'})), continue; end
%!     key = [name fields{2}];
%!     if any(strcmp(key, seen)) || ~strcmp(fields{7}, '0'), continue; end
%!     words = strsplit(fields{5}, ',');
%!     args = cellfun(@hex2num, words, 'UniformOutput', false);
%!     if strcmp(fields{2}, 'f32'), args = cellfun(@single, args, 'UniformOutput', false); end
%!     value = feval(['ricemath.dimensional.' name], args{:});
%!     expected = hex2num(fields{6});
%!     if strcmp(fields{2}, 'f32')
%!         assert(isa(value, 'single'));
%!         assert(typecast(value, 'uint32'), typecast(single(expected), 'uint32'));
%!     else
%!         assert(typecast(value, 'uint64'), typecast(expected, 'uint64'));
%!     end
%!     seen{end + 1} = key;
%!     if numel(seen) == 6, break; end
%! end
%! assert(numel(seen), 6);
%!test
%! assert(ricemath.dimensional.mach([2; 4], [2, 4, 8]), [1, .5, .25; 2, 1, .5]);
%! assert(size(ricemath.dimensional.mach(zeros(0, 3), 2)), [0, 3]);
%! try
%!     ricemath.dimensional.mach(1, 0);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:dimensional:invalid_input');
%!     assert(~isempty(strfind(fault.message, 'c')));
%! end
%! text = fileread('Cargo.toml');
%! token = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.dimensional.version(), token{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(names))
%!     path = fullfile('matlab/generated/+ricemath/+dimensional', [name{1} '.m']);
%!     assert(exist(path, 'file'), 2);
%! end
%! value = ricemath.dimensional.rational_new(int64(6), int64(4));
%! assert(value.num, int64(3));
%! assert(value.den, int64(2));

%!test
%! value = ricemath.dimensional.mach(single([2; 4]), [2, 4]);
%! assert(isa(value, 'single'));
%! assert(value, single([1, .5; 2, 1]));
%! for args = {{ones(2), ones(3)}, {1i, 2}, {sparse(1), 2}, {'x', 2}}
%!     try
%!         ricemath.dimensional.mach(args{1}{:});
%!         error('test:missing', 'Expected an input error');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:dimensional:invalid_input');
%!     end
%! end
