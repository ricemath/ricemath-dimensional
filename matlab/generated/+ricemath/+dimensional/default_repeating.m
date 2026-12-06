function varargout = default_repeating(varargin)
% DEFAULT_REPEATING Call the C default_repeating function.
% Usage: out = ricemath.dimensional.default_repeating(vars)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('default_repeating', varargin{:});
end
