% Error forms preserve the C status and Rust display text.
% Copyright (c) 2026 Kevin J. Rice

%!test
%! % Given invalid input, both output forms expose the same fault.
%! [value, err] = ricemath.dimensional.mach(1, 0);
%! assert(isempty(value));
%! assert(err.status, 513);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'c');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, 'invalid input c: must be finite and greater than 0');
%! assert(~isfield(err, 'expected'));
%! try
%!     ricemath.dimensional.mach(1, 0);
%!     error('test:missing', 'Expected an exception');
%! catch fault
%!     assert(fault.identifier, 'ricemath:dimensional:invalid_input');
%!     assert(fault.message, err.message);
%! end

%!test
%! % Given overflow, the no-value kind survives both forms.
%! [value, err] = ricemath.dimensional.mach(realmax, realmin);
%! assert(isempty(value));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(err.field, '');
%! assert(err.message, ['no value: ' err.reason]);
%! try
%!     ricemath.dimensional.mach(realmax, realmin);
%!     error('test:missing', 'Expected an exception');
%! catch fault
%!     assert(fault.identifier, 'ricemath:dimensional:no_value');
%!     assert(fault.message, err.message);
%! end

%!test
%! [value, err] = ricemath.dimensional.mach(single(2), 4);
%! assert(value, single(0.5));
%! assert(isempty(err));
%! [value, err] = ricemath.dimensional.pi_value( ...
%!     struct('num', int64(1), 'den', int64(1)), []);
%! assert(isempty(value));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'values');

%!test
%! [value, err] = ricemath.dimensional.version();
%! assert(ischar(value) && isempty(err));
