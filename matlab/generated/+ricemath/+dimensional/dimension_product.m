function varargout = dimension_product(varargin)
% DIMENSION_PRODUCT Call the C dimension_product function.
% Usage: out = ricemath.dimensional.dimension_product(a, b)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('dimension_product', varargin{:});
end
