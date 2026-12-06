% Copyright (c) 2026 Kevin J. Rice
% Given slice inputs, when wrappers call Rust, then exact results and shapes agree.
% Expected integers, rationals, text and float bits were recorded from Rust
% functions through their C exports: vars = [L, T, L/T], group = [1, -1], values = [6, 2].

%!shared l, t, vars, group
%! l = struct('exponents', int32([0 1 0 0 0 0 0]));
%! t = struct('exponents', int32([0 0 1 0 0 0 0]));
%! speed = struct('exponents', int32([0 1 -1 0 0 0 0]));
%! vars = [l t speed];
%! group = struct('num', {int64(1), int64(-1)}, 'den', {int64(1), int64(1)});

%!test
%! assert(ricemath.dimensional.rank(vars), uint64(2));
%! d = ricemath.dimensional.product_dimension(vars, int64([-1 1 1]));
%! assert(d.exponents, zeros(1, 7, 'int32'));
%! assert(ricemath.dimensional.format_dimension(l), 'L');
%! basis = ricemath.dimensional.nullspace_basis(vars);
%! assert(basis, int64([-1; 1; 1; zeros(13, 1)]));
%! assert(ricemath.dimensional.default_repeating(vars), uint64([0; 1]));
%! assert(ricemath.dimensional.repeating_by_preference(vars, uint64([2 1 0])), ...
%!        uint64([2; 1]));
%! assert(ricemath.dimensional.is_repeating_set(vars, uint64([0 1])), uint64(1));
%! rows = ricemath.dimensional.pi_groups(vars, uint64([0 1]));
%! assert(size(rows), [16 1]);
%! assert([rows.num]', int64([-1; 1; 1; zeros(13, 1)]));
%! assert([rows.den]', ones(16, 1, 'int64'));

%!test
%! value = ricemath.dimensional.pi_value(group, [6 2]);
%! assert(typecast(value, 'uint64'), bitshift(uint64(hex2dec('40080000')), 32));
%! value = ricemath.dimensional.prototype_value(group, [6 2], [1 4], uint64(0));
%! assert(typecast(value, 'uint64'), bitshift(uint64(hex2dec('40280000')), 32));
%! value = ricemath.dimensional.pi_value(group, single([6; 2]));
%! assert(typecast(value, 'uint32'), uint32(hex2dec('40400000')));
%! value = ricemath.dimensional.prototype_value(group, single([6 2]), [1; 4], uint64(0));
%! assert(typecast(value, 'uint32'), uint32(hex2dec('41400000')));

%!test
%! e = ricemath.dimensional.echelon_form(vars);
%! assert(e.rank, int32(2));
%! assert(e.variables, int32(3));
%! assert(ricemath.dimensional.parse_dimension('L'), l);
%! n = ricemath.dimensional.find('Re');
%! assert(n.function, 'reynolds');
%! assert(ricemath.dimensional.rank(vars'), uint64(2));

%!test
%! zero = struct('exponents', zeros(1, 7, 'int32'));
%! assert(size(ricemath.dimensional.default_repeating(zero)), [0 1]);
%! assert(ricemath.dimensional.is_repeating_set(zero, uint64([])), uint64(1));
%! rows = ricemath.dimensional.pi_groups(zero, uint64([]));
%! assert(rows(1).num, int64(1));
%! assert(size(ricemath.dimensional.nullspace_basis([l t])), [0 1]);

%!test
%! % Given two free variables, when buffers return, then C rows flatten in order.
%! basis = ricemath.dimensional.nullspace_basis([vars l]);
%! assert(size(basis), [32 1]);
%! assert(basis, int64([-1; 1; 1; zeros(13, 1); -1; 0; 0; 1; zeros(12, 1)]));
%! rows = ricemath.dimensional.pi_groups([vars l], uint64([0; 1]));
%! assert([rows.num]', basis);
%! assert([rows.den]', ones(32, 1, 'int64'));
%! rows = ricemath.dimensional.pi_groups(repmat(l, 1, 16), uint64(0));
%! assert(size(rows), [240 1]);
%! assert(rows(1).num, int64(-1));
%! assert(rows(end).num, int64(1));
%! d = ricemath.dimensional.parse_dimension('M L^-1 T^-2');
%! expected = 'M L^-1 T^-2';
%! assert(ricemath.dimensional.format_dimension(d), expected');
%! assert(size(ricemath.dimensional.format_dimension(d)), [11 1]);

%!test
%! % Given the header, when checked, then no function is skipped and no file drifts.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(skipped, '');
%! [status, drift] = system('python3 -I tools/matlab/gen_mex.py --check');
%! assert(status, 0);
%! assert(drift, '');

%!test
%! calls = {@() ricemath.dimensional.rank(vars([])), ...
%!          @() ricemath.dimensional.product_dimension(vars, int64([1 2])), ...
%!          @() ricemath.dimensional.format_dimension(repmat(l, 1, 2)), ...
%!          @() ricemath.dimensional.nullspace_basis(vars([])), ...
%!          @() ricemath.dimensional.default_repeating(vars([])), ...
%!          @() ricemath.dimensional.repeating_by_preference(vars, uint64([0 1])), ...
%!          @() ricemath.dimensional.is_repeating_set(vars, uint64([0 1 2 3])), ...
%!          @() ricemath.dimensional.pi_groups(vars, uint64(0)), ...
%!          @() ricemath.dimensional.pi_value(group, 6), ...
%!          @() ricemath.dimensional.prototype_value(group, [6 2], 4, uint64(0)), ...
%!          @() ricemath.dimensional.rank(repmat(l, 2, 2)), ...
%!          @() ricemath.dimensional.pi_value(group, complex([6 2], 1)), ...
%!          @() ricemath.dimensional.pi_value(group, sparse([6 2])), ...
%!          @() ricemath.dimensional.rank(struct('missing', 1)), ...
%!          @() ricemath.dimensional.pi_value(group, ones(2, 2)), ...
%!          @() ricemath.dimensional.pi_value(group, [6 0]), ...
%!          @() ricemath.dimensional.prototype_value(group, [6 2], [1 4], uint64(2)), ...
%!          @() ricemath.dimensional.parse_dimension(['L' char(0) 'T'])};
%! for index = 1:numel(calls)
%!     identifier = '';
%!     try
%!         calls{index}();
%!     catch fault
%!         identifier = fault.identifier;
%!     end
%!     assert(identifier, 'ricemath:dimensional:invalid_input');
%! end
