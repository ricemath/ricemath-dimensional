function varargout = rational_checked_mul(varargin)
% RATIONAL_CHECKED_MUL Call the C rational_checked_mul function.
% Usage: out = ricemath.dimensional.rational_checked_mul(a, b)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('rational_checked_mul', varargin{:});
end
