function varargout = rational_new(varargin)
% RATIONAL_NEW Call the C rational_new function.
% Usage: out = ricemath.dimensional.rational_new(num, den)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('rational_new', varargin{:});
end
