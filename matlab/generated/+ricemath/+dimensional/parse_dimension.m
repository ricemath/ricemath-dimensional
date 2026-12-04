function varargout = parse_dimension(varargin)
% PARSE_DIMENSION Call the C parse_dimension function.
% Usage: out = ricemath.dimensional.parse_dimension(text)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('parse_dimension', varargin{:});
end
