function varargout = format_dimension(varargin)
% FORMAT_DIMENSION Call the C format_dimension function.
% Usage: out = ricemath.dimensional.format_dimension(d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('format_dimension', varargin{:});
end
