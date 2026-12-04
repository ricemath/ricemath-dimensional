function varargout = repeating_by_preference(varargin)
% REPEATING_BY_PREFERENCE Call the C repeating_by_preference function.
% Usage: out = ricemath.dimensional.repeating_by_preference(vars, order)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('repeating_by_preference', varargin{:});
end
