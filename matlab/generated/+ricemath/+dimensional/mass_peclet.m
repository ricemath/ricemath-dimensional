function varargout = mass_peclet(varargin)
% MASS_PECLET Call the C mass_peclet function.
% Usage: out = ricemath.dimensional.mass_peclet(v, l, d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('mass_peclet', varargin{:});
end
